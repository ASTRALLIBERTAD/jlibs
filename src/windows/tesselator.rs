// crates/jlibs/src/windows/tesselator.rs
// Mirrors: Tesselator class used throughout LevelRenderer / GameRenderer.
//
// The original Tesselator buffers vertex data into a command buffer (on Xbox/PS3)
// or a plain VBO (on PC). Here we buffer into a Vec<Vertex> and flush to a
// dynamic D3D11 vertex buffer on end().
//
// The vertex layout matches the input signature of world.vs.hlsl.

/// Single vertex. Matches VS_INPUT in world.vs.hlsl.
/// Packed as: pos(12) + color(16) + uv0(8) + uv1(8) + normal(12) = 56 bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub color: [f32; 4], // rgba — mirrors Tesselator::color(r, g, b, a)
    pub uv0: [f32; 2],   // terrain atlas UV
    pub uv1: [f32; 2],   // light map UV (from tex2() call)
    pub normal: [f32; 3],
}

/// Primitive topology. Mirrors: GL_QUADS / GL_LINES / GL_TRIANGLE_FAN etc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Topology {
    #[default]
    Quads, // GL_QUADS  — most terrain/entity geometry
    Lines,       // GL_LINES
    LineStrip,   // GL_LINE_STRIP
    Triangles,   // GL_TRIANGLES
    TriangleFan, // GL_TRIANGLE_FAN  (used for sun/moon/sunrise cone)
    TriangleStrip,
}

/// Mirrors: the Tesselator class.
/// Accumulates vertices, then flushes to a D3D11 dynamic VB via Tesselator::end().
pub struct Tesselator {
    verts: Vec<Vertex>,
    topology: Topology,

    // Current state — mirrors the Tesselator's running fields
    cur_color: [f32; 4],
    cur_uv0: [f32; 2],
    cur_uv1: [f32; 2],
    cur_normal: [f32; 3],
    cur_offset: [f32; 3], // mirrors Tesselator::offset(x, y, z)

    // Pending batches ready to submit
    pub batches: Vec<Batch>,
}

/// One completed batch — a topology + vertex slice index range.
/// After end() is called, the batch is pushed here and the caller
/// flushes it to the GPU.
#[derive(Debug, Clone)]
pub struct Batch {
    pub topology: Topology,
    pub verts: Vec<Vertex>,
    pub index_quads: bool, // true if topology==Quads (generate indices 0,1,2,0,2,3)
}

impl Default for Tesselator {
    fn default() -> Self {
        Self::new()
    }
}

impl Tesselator {
    pub fn new() -> Self {
        Self {
            verts: Vec::with_capacity(4096),
            topology: Topology::Quads,
            cur_color: [1.0, 1.0, 1.0, 1.0],
            cur_uv0: [0.0, 0.0],
            cur_uv1: [0.0, 0.0],
            cur_normal: [0.0, 1.0, 0.0],
            cur_offset: [0.0, 0.0, 0.0],
            batches: Vec::new(),
        }
    }

    // State setters (mirrors Tesselator field setters)

    /// Mirrors: Tesselator::begin() — default GL_QUADS
    pub fn begin(&mut self) {
        self.begin_topology(Topology::Quads);
    }

    /// Mirrors: Tesselator::begin(GL_LINES) etc.
    pub fn begin_topology(&mut self, topo: Topology) {
        self.verts.clear();
        self.topology = topo;
    }

    /// Mirrors: Tesselator::color(r, g, b, a) — float version
    pub fn color_f(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.cur_color = [r, g, b, a];
    }

    /// Mirrors: Tesselator::color(hex) — 0xRRGGBB packed int
    pub fn color_hex(&mut self, hex: u32) {
        let r = ((hex >> 16) & 0xFF) as f32 / 255.0;
        let g = ((hex >> 8) & 0xFF) as f32 / 255.0;
        let b = (hex & 0xFF) as f32 / 255.0;
        self.cur_color = [r, g, b, 1.0];
    }

    /// Mirrors: Tesselator::color(r, g, b) — no alpha, alpha=1
    pub fn color_rgb(&mut self, r: f32, g: f32, b: f32) {
        self.color_f(r, g, b, 1.0);
    }

    /// Mirrors: Tesselator::tex2(light_color) — sets light map UV
    /// The light_color encodes sky (bits 20-24) and block (bits 4-8) light levels.
    /// We convert to a (u, v) into the 16x16 light texture, matching
    /// the original formula: sky=i/16, block=i%16.
    pub fn tex2(&mut self, light_color: i32) {
        let sky = ((light_color >> 20) & 0xF) as f32;
        let block = ((light_color >> 4) & 0xF) as f32;
        self.cur_uv1 = [block / 16.0, sky / 16.0];
    }

    /// Mirrors: Tesselator::normal(x, y, z)
    pub fn normal(&mut self, x: f32, y: f32, z: f32) {
        self.cur_normal = [x, y, z];
    }

    /// Mirrors: Tesselator::offset(x, y, z) — world-space translation applied to all verts
    pub fn set_offset(&mut self, x: f32, y: f32, z: f32) {
        self.cur_offset = [x, y, z];
    }

    // Vertex emitters

    /// Mirrors: Tesselator::vertex(x, y, z)
    pub fn vertex(&mut self, x: f32, y: f32, z: f32) {
        self.verts.push(Vertex {
            pos: [
                x + self.cur_offset[0],
                y + self.cur_offset[1],
                z + self.cur_offset[2],
            ],
            color: self.cur_color,
            uv0: self.cur_uv0,
            uv1: self.cur_uv1,
            normal: self.cur_normal,
        });
    }

    /// Mirrors: Tesselator::vertexUV(x, y, z, u, v)
    pub fn vertex_uv(&mut self, x: f32, y: f32, z: f32, u: f32, v: f32) {
        self.cur_uv0 = [u, v];
        self.vertex(x, y, z);
    }

    /// Mirrors: Tesselator::end() — finalises the current batch
    pub fn end(&mut self) {
        if self.verts.is_empty() {
            return;
        }
        self.batches.push(Batch {
            topology: self.topology,
            verts: std::mem::take(&mut self.verts),
            index_quads: self.topology == Topology::Quads,
        });
        self.verts = Vec::with_capacity(4096);
    }

    /// Clears all accumulated batches after they have been submitted to the GPU.
    pub fn clear_batches(&mut self) {
        self.batches.clear();
    }

    /// Generates a flat index buffer from a quad vertex buffer.
    /// Each quad (4 verts) → 2 triangles (6 indices): 0,1,2, 0,2,3
    /// Mirrors the implicit quad→triangle expansion the original GL does.
    pub fn generate_quad_indices(quad_count: usize) -> Vec<u32> {
        let mut idx = Vec::with_capacity(quad_count * 6);
        for q in 0..quad_count as u32 {
            let base = q * 4;
            idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
        idx
    }
}
