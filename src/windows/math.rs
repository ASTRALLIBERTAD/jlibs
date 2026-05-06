// crates/jlibs/src/windows/math.rs
// Minimal matrix and vector types for the D3D11 renderer.
// Mirrors the OpenGL matrix stack used in GameRenderer / LevelRenderer.
// All matrices are column-major to match HLSL float4x4.

use std::ops::Mul;

/// 4x4 column-major matrix. Matches HLSL float4x4.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Mat4 {
    pub cols: [[f32; 4]; 4],
}

impl Mat4 {
    pub fn identity() -> Self {
        Self {
            cols: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// Mirrors: gluPerspective(fov_y_deg, aspect, near, far)
    pub fn perspective(fov_y_deg: f32, aspect: f32, near: f32, far: f32) -> Self {
        let f = 1.0 / (fov_y_deg.to_radians() * 0.5).tan();
        let nf = 1.0 / (near - far);
        Self {
            cols: [
                [f / aspect, 0.0, 0.0, 0.0],
                [0.0, f, 0.0, 0.0],
                [0.0, 0.0, (far + near) * nf, -1.0],
                [0.0, 0.0, 2.0 * far * near * nf, 0.0],
            ],
        }
    }

    /// Mirrors: glOrtho(left, right, bottom, top, near, far)
    pub fn ortho(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self {
        let rl = 1.0 / (right - left);
        let tb = 1.0 / (top - bottom);
        let fn_ = 1.0 / (far - near);
        Self {
            cols: [
                [2.0 * rl, 0.0, 0.0, 0.0],
                [0.0, 2.0 * tb, 0.0, 0.0],
                [0.0, 0.0, -2.0 * fn_, 0.0],
                [
                    -(right + left) * rl,
                    -(top + bottom) * tb,
                    -(far + near) * fn_,
                    1.0,
                ],
            ],
        }
    }

    /// Mirrors: glTranslatef(x, y, z)
    pub fn translation(x: f32, y: f32, z: f32) -> Self {
        let mut m = Self::identity();
        m.cols[3][0] = x;
        m.cols[3][1] = y;
        m.cols[3][2] = z;
        m
    }

    /// Mirrors: glRotatef(angle_deg, ax, ay, az)
    pub fn rotation(angle_deg: f32, ax: f32, ay: f32, az: f32) -> Self {
        let angle = angle_deg.to_radians();
        let (s, c) = (angle.sin(), angle.cos());
        let t = 1.0 - c;
        let len = (ax * ax + ay * ay + az * az).sqrt();
        if len == 0.0 {
            return Self::identity();
        }
        let (x, y, z) = (ax / len, ay / len, az / len);
        Self {
            cols: [
                [t * x * x + c, t * x * y + s * z, t * x * z - s * y, 0.0],
                [t * x * y - s * z, t * y * y + c, t * y * z + s * x, 0.0],
                [t * x * z + s * y, t * y * z - s * x, t * z * z + c, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// Mirrors: glScalef(x, y, z)
    pub fn scale(x: f32, y: f32, z: f32) -> Self {
        let mut m = Self::identity();
        m.cols[0][0] = x;
        m.cols[1][1] = y;
        m.cols[2][2] = z;
        m
    }

    pub fn transpose(&self) -> Self {
        let c = &self.cols;
        Self {
            cols: [
                [c[0][0], c[1][0], c[2][0], c[3][0]],
                [c[0][1], c[1][1], c[2][1], c[3][1]],
                [c[0][2], c[1][2], c[2][2], c[3][2]],
                [c[0][3], c[1][3], c[2][3], c[3][3]],
            ],
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(self.cols.as_ptr() as *const u8, std::mem::size_of::<Self>())
        }
    }
}

impl Mul for Mat4 {
    type Output = Mat4;
    /// Column-major matrix multiply. Mirrors: OpenGL matrix stack push.
    fn mul(self, rhs: Mat4) -> Mat4 {
        let mut out = Mat4::identity();
        for col in 0..4 {
            for row in 0..4 {
                out.cols[col][row] = (0..4).map(|k| self.cols[k][row] * rhs.cols[col][k]).sum();
            }
        }
        out
    }
}

// Matrix stack — mirrors glPushMatrix / glPopMatrix / glLoadIdentity
pub struct MatrixStack {
    stack: Vec<Mat4>,
}

impl Default for MatrixStack {
    fn default() -> Self {
        Self::new()
    }
}

impl MatrixStack {
    pub fn new() -> Self {
        Self {
            stack: vec![Mat4::identity()],
        }
    }

    pub fn top(&self) -> &Mat4 {
        self.stack.last().unwrap()
    }

    /// Mirrors: glPushMatrix()
    pub fn push(&mut self) {
        let top = *self.top();
        self.stack.push(top);
    }

    /// Mirrors: glPopMatrix()
    pub fn pop(&mut self) {
        if self.stack.len() > 1 {
            self.stack.pop();
        }
    }

    /// Mirrors: glLoadIdentity()
    pub fn load_identity(&mut self) {
        *self.stack.last_mut().unwrap() = Mat4::identity();
    }

    /// Mirrors: glLoadMatrixf(m)
    pub fn load(&mut self, m: Mat4) {
        *self.stack.last_mut().unwrap() = m;
    }

    /// Mirrors: glMultMatrixf — right-multiplies current top by m
    pub fn mul(&mut self, m: Mat4) {
        let top = *self.top();
        *self.stack.last_mut().unwrap() = top * m;
    }

    pub fn translate(&mut self, x: f32, y: f32, z: f32) {
        self.mul(Mat4::translation(x, y, z));
    }
    pub fn rotate(&mut self, deg: f32, ax: f32, ay: f32, az: f32) {
        self.mul(Mat4::rotation(deg, ax, ay, az));
    }
    pub fn scale(&mut self, x: f32, y: f32, z: f32) {
        self.mul(Mat4::scale(x, y, z));
    }
}

// Fog parameters — mirrors glFogi / glFogf
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct FogParams {
    pub color: [f32; 4], // r, g, b, unused
    pub start: f32,
    pub end: f32,
    pub density: f32,
    pub mode: i32, // 0=none, 1=GL_LINEAR, 2=GL_EXP
}

// PerFrame constant buffer — mirrors the full GL state we upload each frame
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PerFrameCBuffer {
    pub projection: Mat4,
    pub modelview: Mat4,
    pub texture_matrix: Mat4,
    pub fog: FogParams,
    pub light_uv_scale: [f32; 2],
    pub light_uv_bias: [f32; 2],
}

// PerDraw constant buffer — mirrors per-draw-call GL state
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PerDrawCBuffer {
    pub tint_color: [f32; 4], // mirrors glColor4f
    pub alpha_ref: f32,       // mirrors glAlphaFunc threshold
    pub tex_flags: u32,       // bit 0 = albedo, bit 1 = lightmap
    pub _pad: [f32; 2],
}

impl Default for PerDrawCBuffer {
    fn default() -> Self {
        Self {
            tint_color: [1.0, 1.0, 1.0, 1.0],
            alpha_ref: 0.1,
            tex_flags: 1,
            _pad: [0.0; 2],
        }
    }
}
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FogMode {
    #[default]
    None = 0,
    Linear = 1, // GL_LINEAR — start/end distance based
    Exp = 2,    // GL_EXP   — density based (water, lava, clouds)
}
