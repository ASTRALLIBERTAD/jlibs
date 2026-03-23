// crates/jlibs/src/windows/render.rs
// Windows D3D11 implementation of RenderManager.
// Step 2: D3D11 device, swap chain, RTV, DSV — already working.
// Step 5: shader pipeline, constant buffers, dynamic VB/IB, Tesselator flush.
use crate::render::{RenderManager, ViewportType};
use std::mem;
use windows::core::PCSTR;
use windows::Win32::{
    Foundation::HWND,
    Graphics::{
        Direct3D::{
            D3D_DRIVER_TYPE_HARDWARE, D3D_PRIMITIVE_TOPOLOGY_LINELIST,
            D3D_PRIMITIVE_TOPOLOGY_LINESTRIP, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
        },
        Direct3D11::{
            D3D11CreateDeviceAndSwapChain, ID3D11Buffer, ID3D11DepthStencilView, ID3D11Device,
            ID3D11DeviceContext, ID3D11InputLayout, ID3D11PixelShader, ID3D11RenderTargetView,
            ID3D11Texture2D, ID3D11VertexShader, D3D11_BIND_CONSTANT_BUFFER,
            D3D11_BIND_DEPTH_STENCIL, D3D11_BIND_INDEX_BUFFER, D3D11_BIND_VERTEX_BUFFER,
            D3D11_BUFFER_DESC, D3D11_CLEAR_DEPTH, D3D11_CLEAR_STENCIL, D3D11_CPU_ACCESS_WRITE,
            D3D11_CREATE_DEVICE_FLAG, D3D11_DEPTH_STENCIL_VIEW_DESC, D3D11_DSV_DIMENSION_TEXTURE2D,
            D3D11_INPUT_ELEMENT_DESC, D3D11_INPUT_PER_VERTEX_DATA, D3D11_MAPPED_SUBRESOURCE,
            D3D11_MAP_WRITE_DISCARD, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT,
            D3D11_USAGE_DYNAMIC, D3D11_VIEWPORT,
        },
        Dxgi::{
            Common::{
                DXGI_FORMAT_D24_UNORM_S8_UINT, DXGI_FORMAT_R32G32B32A32_FLOAT,
                DXGI_FORMAT_R32G32B32_FLOAT, DXGI_FORMAT_R32G32_FLOAT, DXGI_FORMAT_R32_UINT,
                DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_MODE_DESC, DXGI_RATIONAL, DXGI_SAMPLE_DESC,
            },
            IDXGISwapChain, DXGI_PRESENT, DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_CHAIN_FLAG,
            DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH, DXGI_SWAP_EFFECT_DISCARD,
            DXGI_USAGE_RENDER_TARGET_OUTPUT, DXGI_USAGE_SHADER_INPUT,
        },
    },
};

use crate::windows::math::{FogParams, MatrixStack, PerDrawCBuffer, PerFrameCBuffer};
use crate::windows::tesselator::{Batch, Tesselator, Topology, Vertex};

// Shader bytecode — compiled by build.rs from src/windows/shaders/*.hlsl.
// build.rs writes .cso files to OUT_DIR; include_bytes! embeds them here.
// build.rs writes empty stubs if the source doesn't exist yet, so
// create_shader_pipeline() will skip gracefully until real shaders are present.
static WORLD_VS_BYTECODE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/world_vs.cso"));
static WORLD_PS_BYTECODE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/world_ps.cso"));

const MAX_DYNAMIC_VERTS: usize = 65536;
const MAX_DYNAMIC_INDICES: usize = MAX_DYNAMIC_VERTS / 4 * 6;

pub struct WindowsRenderManager {
    // core D3D11 objects
    device: Option<ID3D11Device>,
    context: Option<ID3D11DeviceContext>,
    swap_chain: Option<IDXGISwapChain>,
    rtv: Option<ID3D11RenderTargetView>,
    dsv: Option<ID3D11DepthStencilView>,
    depth_buffer: Option<ID3D11Texture2D>,

    pub backbuffer_width: u32,
    pub backbuffer_height: u32,
    pub is_widescreen: bool,
    suspended: bool,

    // shader pipeline
    vs_world: Option<ID3D11VertexShader>,
    ps_world: Option<ID3D11PixelShader>,
    input_layout: Option<ID3D11InputLayout>,

    // constant buffers
    cb_per_frame: Option<ID3D11Buffer>,
    cb_per_draw: Option<ID3D11Buffer>,

    // dynamic geometry buffers
    vb_dynamic: Option<ID3D11Buffer>,
    ib_dynamic: Option<ID3D11Buffer>,

    // CPU-side state
    /// Mirrors: GL_PROJECTION matrix stack
    pub projection: MatrixStack,
    /// Mirrors: GL_MODELVIEW matrix stack
    pub modelview: MatrixStack,
    /// Mirrors: GL_TEXTURE matrix (for cloud UV scroll)
    pub texture: MatrixStack,
    /// Mirrors: glFogi/glFogf state
    pub fog: FogParams,
    /// Mirrors: glColor4f tint
    pub tint: [f32; 4],
    /// Mirrors: glAlphaFunc threshold
    pub alpha_ref: f32,
    /// Which texture units are active (bit 0=albedo, bit 1=lightmap)
    pub tex_flags: u32,
    /// Mirrors:  glClearColor
    pub clear_color: [f32; 4],

    /// Mirrors: Tesselator::getInstance()
    pub tess: Tesselator,
}

impl Default for WindowsRenderManager {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsRenderManager {
    pub fn new() -> Self {
        Self {
            device: None,
            context: None,
            swap_chain: None,
            rtv: None,
            dsv: None,
            depth_buffer: None,
            backbuffer_width: 1920,
            backbuffer_height: 1080,
            is_widescreen: true,
            suspended: false,
            vs_world: None,
            ps_world: None,
            input_layout: None,
            cb_per_frame: None,
            cb_per_draw: None,
            vb_dynamic: None,
            ib_dynamic: None,
            projection: MatrixStack::new(),
            modelview: MatrixStack::new(),
            texture: MatrixStack::new(),
            fog: FogParams::default(),
            tint: [1.0, 1.0, 1.0, 1.0],
            alpha_ref: 0.1,
            tex_flags: 1,
            clear_color: [0.0, 0.125, 0.3, 1.0],
            tess: Tesselator::new(),
        }
    }

    // init_device — mirrors InitDevice()
    // also create shader pipeline + GPU buffers.
    pub fn init_device(&mut self, hwnd: HWND, width: u32, height: u32) {
        self.backbuffer_width = width;
        self.backbuffer_height = height;

        let sd = DXGI_SWAP_CHAIN_DESC {
            BufferCount: 1,
            BufferDesc: DXGI_MODE_DESC {
                Width: width,
                Height: height,
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                RefreshRate: DXGI_RATIONAL {
                    Numerator: 60,
                    Denominator: 1,
                },
                ..Default::default()
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT | DXGI_USAGE_SHADER_INPUT,
            OutputWindow: hwnd,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Windowed: true.into(),
            SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
            Flags: DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH.0 as u32,
            ..Default::default()
        };

        let mut device: Option<ID3D11Device> = None;
        let mut context: Option<ID3D11DeviceContext> = None;
        let mut swap_chain: Option<IDXGISwapChain> = None;

        let device_flags = D3D11_CREATE_DEVICE_FLAG(0);
        unsafe {
            D3D11CreateDeviceAndSwapChain(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                windows::Win32::Foundation::HMODULE(std::ptr::null_mut()),
                device_flags,
                None,
                D3D11_SDK_VERSION,
                Some(&sd),
                Some(&mut swap_chain),
                Some(&mut device),
                None,
                Some(&mut context),
            )
            .expect("D3D11CreateDeviceAndSwapChain failed");
        }

        self.device = device;
        self.context = context;
        self.swap_chain = swap_chain;

        self.create_render_targets(width, height);
        self.create_shader_pipeline(); // Step 5
        self.create_constant_buffers(); // Step 5
        self.create_dynamic_buffers(); // Step 5

        println!(
            "InitDevice complete — {}x{} D3D11 (Step 5 pipeline ready)",
            width, height
        );
    }

    // resize — mirrors ResizeD3D()
    pub fn resize(&mut self, new_width: u32, new_height: u32) {
        if new_width == 0 || new_height == 0 {
            return;
        }
        let Some(context) = &self.context else { return };
        let Some(swap_chain) = &self.swap_chain else {
            return;
        };

        self.backbuffer_width = new_width;
        self.backbuffer_height = new_height;

        unsafe {
            context.ClearState();
            context.Flush();
        }

        self.rtv = None;
        self.dsv = None;
        self.depth_buffer = None;

        unsafe {
            swap_chain
                .ResizeBuffers(
                    1,
                    new_width,
                    new_height,
                    DXGI_FORMAT_R8G8B8A8_UNORM,
                    DXGI_SWAP_CHAIN_FLAG(0),
                )
                .expect("ResizeBuffers failed");
        }

        self.create_render_targets(new_width, new_height);
    }

    fn create_render_targets(&mut self, width: u32, height: u32) {
        let device = self.device.as_ref().expect("device not initialised");
        let context = self.context.as_ref().expect("context not initialised");
        let swap_chain = self
            .swap_chain
            .as_ref()
            .expect("swap chain not initialised");

        let back_buffer: ID3D11Texture2D =
            unsafe { swap_chain.GetBuffer(0).expect("GetBuffer(0) failed") };

        let mut rtv: Option<ID3D11RenderTargetView> = None;
        unsafe {
            device
                .CreateRenderTargetView(&back_buffer, None, Some(&mut rtv))
                .expect("CreateRenderTargetView failed");
        }
        let rtv = rtv.unwrap();

        let depth_desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_D24_UNORM_S8_UINT,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_DEPTH_STENCIL.0 as u32,
            ..Default::default()
        };

        let mut depth_buffer: Option<ID3D11Texture2D> = None;
        unsafe {
            device
                .CreateTexture2D(&depth_desc, None, Some(&mut depth_buffer))
                .expect("CreateTexture2D (depth) failed");
        }
        let depth_buffer = depth_buffer.unwrap();

        let dsv_desc = D3D11_DEPTH_STENCIL_VIEW_DESC {
            Format: DXGI_FORMAT_D24_UNORM_S8_UINT,
            ViewDimension: D3D11_DSV_DIMENSION_TEXTURE2D,
            ..Default::default()
        };
        let mut dsv: Option<ID3D11DepthStencilView> = None;
        unsafe {
            device
                .CreateDepthStencilView(&depth_buffer, Some(&dsv_desc), Some(&mut dsv))
                .expect("CreateDepthStencilView failed");
        }
        let dsv = dsv.unwrap();

        unsafe {
            context.OMSetRenderTargets(Some(&[Some(rtv.clone())]), &dsv);
            context.RSSetViewports(Some(&[D3D11_VIEWPORT {
                Width: width as f32,
                Height: height as f32,
                MinDepth: 0.0,
                MaxDepth: 1.0,
                TopLeftX: 0.0,
                TopLeftY: 0.0,
            }]));
        }

        self.rtv = Some(rtv);
        self.dsv = Some(dsv);
        self.depth_buffer = Some(depth_buffer);
    }

    // Step 5: shader pipeline
    fn create_shader_pipeline(&mut self) {
        if WORLD_VS_BYTECODE.is_empty() || WORLD_PS_BYTECODE.is_empty() {
            println!("Note: shader bytecode not compiled yet — skipping pipeline (Step 5b).");
            return;
        }

        let device = self.device.as_ref().unwrap();
        unsafe {
            let mut vs = None;
            device
                .CreateVertexShader(WORLD_VS_BYTECODE, None, Some(&mut vs))
                .expect("CreateVertexShader failed");
            self.vs_world = vs;

            let mut ps = None;
            device
                .CreatePixelShader(WORLD_PS_BYTECODE, None, Some(&mut ps))
                .expect("CreatePixelShader failed");
            self.ps_world = ps;

            // Input layout — matches Vertex struct and VS_INPUT in world_vs.hlsl
            let descs = [
                D3D11_INPUT_ELEMENT_DESC {
                    SemanticName: PCSTR(c"POSITION".as_ptr() as *const u8),
                    SemanticIndex: 0,
                    Format: DXGI_FORMAT_R32G32B32_FLOAT,
                    InputSlot: 0,
                    AlignedByteOffset: 0,
                    InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
                    InstanceDataStepRate: 0,
                },
                D3D11_INPUT_ELEMENT_DESC {
                    SemanticName: PCSTR(c"COLOR".as_ptr() as *const u8),
                    SemanticIndex: 0,
                    Format: DXGI_FORMAT_R32G32B32A32_FLOAT,
                    InputSlot: 0,
                    AlignedByteOffset: 12,
                    InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
                    InstanceDataStepRate: 0,
                },
                D3D11_INPUT_ELEMENT_DESC {
                    SemanticName: PCSTR(c"TEXCOORD".as_ptr() as *const u8), // PCSTR(b"TEXCOORD\0".as_ptr()),
                    SemanticIndex: 0,
                    Format: DXGI_FORMAT_R32G32_FLOAT,
                    InputSlot: 0,
                    AlignedByteOffset: 28,
                    InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
                    InstanceDataStepRate: 0,
                },
                D3D11_INPUT_ELEMENT_DESC {
                    SemanticName: PCSTR(c"TEXCOORD".as_ptr() as *const u8),
                    SemanticIndex: 1,
                    Format: DXGI_FORMAT_R32G32_FLOAT,
                    InputSlot: 0,
                    AlignedByteOffset: 36,
                    InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
                    InstanceDataStepRate: 0,
                },
                D3D11_INPUT_ELEMENT_DESC {
                    SemanticName: PCSTR(c"NORMAL".as_ptr() as *const u8),
                    SemanticIndex: 0,
                    Format: DXGI_FORMAT_R32G32B32_FLOAT,
                    InputSlot: 0,
                    AlignedByteOffset: 44,
                    InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
                    InstanceDataStepRate: 0,
                },
            ];

            let mut layout = None;
            device
                .CreateInputLayout(&descs, WORLD_VS_BYTECODE, Some(&mut layout))
                .expect("CreateInputLayout failed");
            self.input_layout = layout;
        }
    }

    fn create_constant_buffers(&mut self) {
        let device = self.device.as_ref().unwrap();
        let mk_cb = |device: &ID3D11Device, size: usize| -> Option<ID3D11Buffer> {
            let aligned = (size + 15) & !15;
            let desc = D3D11_BUFFER_DESC {
                ByteWidth: aligned as u32,
                Usage: D3D11_USAGE_DYNAMIC,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                ..Default::default()
            };
            let mut buf = None;
            unsafe {
                device
                    .CreateBuffer(&desc, None, Some(&mut buf))
                    .expect("CreateBuffer CB");
            }
            buf
        };
        self.cb_per_frame = mk_cb(device, mem::size_of::<PerFrameCBuffer>());
        self.cb_per_draw = mk_cb(device, mem::size_of::<PerDrawCBuffer>());
    }

    fn create_dynamic_buffers(&mut self) {
        let device = self.device.as_ref().unwrap();
        let mk_buf = |device: &ID3D11Device, byte_size: usize, bind: u32| -> Option<ID3D11Buffer> {
            let desc = D3D11_BUFFER_DESC {
                ByteWidth: byte_size as u32,
                Usage: D3D11_USAGE_DYNAMIC,
                BindFlags: bind,
                CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                ..Default::default()
            };
            let mut buf = None;
            unsafe {
                device
                    .CreateBuffer(&desc, None, Some(&mut buf))
                    .expect("CreateBuffer dyn");
            }
            buf
        };
        self.vb_dynamic = mk_buf(
            device,
            mem::size_of::<Vertex>() * MAX_DYNAMIC_VERTS,
            D3D11_BIND_VERTEX_BUFFER.0 as u32,
        );
        self.ib_dynamic = mk_buf(
            device,
            mem::size_of::<u32>() * MAX_DYNAMIC_INDICES,
            D3D11_BIND_INDEX_BUFFER.0 as u32,
        );
    }

    // per-frame constant buffer upload
    pub fn upload_per_frame(&self) {
        let Some(ctx) = &self.context else { return };
        let Some(cb) = &self.cb_per_frame else { return };

        let data = PerFrameCBuffer {
            // HLSL row-major convention — send transposed matrices
            projection: self.projection.top().transpose(),
            modelview: self.modelview.top().transpose(),
            texture_matrix: self.texture.top().transpose(),
            fog: self.fog,
            light_uv_scale: [1.0 / 16.0, 1.0 / 16.0],
            light_uv_bias: [0.0, 0.0],
        };

        unsafe {
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            ctx.Map(cb, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))
                .expect("Map PerFrame CB");
            std::ptr::copy_nonoverlapping(
                &data as *const _ as *const u8,
                mapped.pData as *mut u8,
                mem::size_of::<PerFrameCBuffer>(),
            );
            ctx.Unmap(cb, 0);
            ctx.VSSetConstantBuffers(0, Some(&[Some(cb.clone())]));
            ctx.PSSetConstantBuffers(0, Some(&[Some(cb.clone())]));
        }
    }

    /// Mirrors: glColor4f + glAlphaFunc — per-draw constants
    pub fn upload_per_draw(&self) {
        let Some(ctx) = &self.context else { return };
        let Some(cb) = &self.cb_per_draw else { return };

        let data = PerDrawCBuffer {
            tint_color: self.tint,
            alpha_ref: self.alpha_ref,
            tex_flags: self.tex_flags,
            _pad: [0.0; 2],
        };

        unsafe {
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            ctx.Map(cb, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))
                .expect("Map PerDraw CB");
            std::ptr::copy_nonoverlapping(
                &data as *const _ as *const u8,
                mapped.pData as *mut u8,
                mem::size_of::<PerDrawCBuffer>(),
            );
            ctx.Unmap(cb, 0);
            ctx.VSSetConstantBuffers(1, Some(&[Some(cb.clone())]));
            ctx.PSSetConstantBuffers(1, Some(&[Some(cb.clone())]));
        }
    }

    // flush Tesselator batches → D3D11 draw calls
    // Mirrors: the implicit command buffer flush in the original
    pub fn flush_tesselator(&mut self) {
        let batches: Vec<Batch> = self.tess.batches.drain(..).collect();
        for batch in &batches {
            self.draw_batch(batch);
        }
    }

    fn draw_batch(&self, batch: &Batch) {
        let Some(ctx) = &self.context else { return };
        let Some(vb) = &self.vb_dynamic else { return };
        let Some(ib) = &self.ib_dynamic else { return };
        if batch.verts.is_empty() {
            return;
        }

        self.upload_per_frame();
        self.upload_per_draw();

        unsafe {
            // Upload vertices
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            ctx.Map(vb, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))
                .expect("Map VB");
            std::ptr::copy_nonoverlapping(
                batch.verts.as_ptr() as *const u8,
                mapped.pData as *mut u8,
                batch.verts.len() * mem::size_of::<Vertex>(),
            );
            ctx.Unmap(vb, 0);

            let stride = mem::size_of::<Vertex>() as u32;
            let offset = 0u32;
            ctx.IASetVertexBuffers(
                0,
                1,
                Some(&Some(vb.clone()) as *const _),
                Some(&stride),
                Some(&offset),
            );

            if batch.index_quads {
                let quad_count = batch.verts.len() / 4;
                let indices = Tesselator::generate_quad_indices(quad_count);

                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                ctx.Map(ib, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))
                    .expect("Map IB");
                std::ptr::copy_nonoverlapping(
                    indices.as_ptr() as *const u8,
                    mapped.pData as *mut u8,
                    indices.len() * mem::size_of::<u32>(),
                );
                ctx.Unmap(ib, 0);

                ctx.IASetIndexBuffer(ib, DXGI_FORMAT_R32_UINT, 0);
                ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
                ctx.DrawIndexed((quad_count * 6) as u32, 0, 0);
            } else {
                let topo = match batch.topology {
                    Topology::Lines => D3D_PRIMITIVE_TOPOLOGY_LINELIST,
                    Topology::LineStrip => D3D_PRIMITIVE_TOPOLOGY_LINESTRIP,
                    Topology::TriangleStrip | Topology::TriangleFan => {
                        D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP
                    }
                    _ => D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
                };
                ctx.IASetPrimitiveTopology(topo);
                ctx.Draw(batch.verts.len() as u32, 0);
            }
        }
    }

    /// Mirrors: RenderManager.StateSetViewport with explicit pixel rect
    pub fn set_viewport_rect(&self, x: f32, y: f32, w: f32, h: f32) {
        let Some(ctx) = &self.context else { return };
        unsafe {
            ctx.RSSetViewports(Some(&[D3D11_VIEWPORT {
                TopLeftX: x,
                TopLeftY: y,
                Width: w,
                Height: h,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            }]));
        }
    }
}

// ---------------------------------------------------------------------------
// RenderManager trait impl
// ---------------------------------------------------------------------------
impl RenderManager for WindowsRenderManager {
    fn start_frame(&mut self) {
        let Some(ctx) = &self.context else { return };
        let Some(rtv) = &self.rtv else { return };
        let Some(dsv) = &self.dsv else { return };
        unsafe {
            ctx.ClearRenderTargetView(rtv, &self.clear_color);
            ctx.ClearDepthStencilView(dsv, D3D11_CLEAR_DEPTH.0 | D3D11_CLEAR_STENCIL.0, 1.0, 0);
        }
        // Bind shader pipeline if ready
        if let (Some(vs), Some(ps), Some(il)) = (&self.vs_world, &self.ps_world, &self.input_layout)
        {
            let ctx = self.context.as_ref().unwrap();
            unsafe {
                ctx.VSSetShader(vs, None);
                ctx.PSSetShader(ps, None);
                ctx.IASetInputLayout(il);
            }
        }
    }

    fn tick(&mut self) {}

    fn present(&mut self) {
        if let Some(sc) = &self.swap_chain {
            unsafe {
                let _ = sc.Present(0, DXGI_PRESENT(0));
            }
        }
    }

    fn is_widescreen(&self) -> bool {
        self.is_widescreen
    }

    fn state_set_viewport(&mut self, viewport: ViewportType) {
        let Some(ctx) = &self.context else { return };
        let w = self.backbuffer_width as f32;
        let h = self.backbuffer_height as f32;
        let hw = w * 0.5;
        let hh = h * 0.5;
        let (x, y, vw, vh) = match viewport {
            ViewportType::Fullscreen => (0.0, 0.0, w, h),
            ViewportType::SplitTop => (0.0, 0.0, w, hh),
            ViewportType::SplitBottom => (0.0, hh, w, hh),
            ViewportType::SplitLeft => (0.0, 0.0, hw, h),
            ViewportType::SplitRight => (hw, 0.0, hw, h),
            ViewportType::QuadrantTopLeft => (0.0, 0.0, hw, hh),
            ViewportType::QuadrantTopRight => (hw, 0.0, hw, hh),
            ViewportType::QuadrantBottomLeft => (0.0, hh, hw, hh),
            ViewportType::QuadrantBottomRight => (hw, hh, hw, hh),
        };
        unsafe {
            ctx.RSSetViewports(Some(&[D3D11_VIEWPORT {
                TopLeftX: x,
                TopLeftY: y,
                Width: vw,
                Height: vh,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            }]));
        }
    }

    fn suspend(&mut self) {
        self.suspended = true;
        if let Some(ctx) = &self.context {
            unsafe {
                ctx.Flush();
            }
        }
    }

    fn resume(&mut self) {
        self.suspended = false;
    }
    fn is_suspended(&self) -> bool {
        self.suspended
    }
}
