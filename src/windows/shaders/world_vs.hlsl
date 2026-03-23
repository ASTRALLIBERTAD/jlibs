// crates/jlibs/src/windows/shaders/world.vs.hlsl
// Vertex shader for world geometry, sky, entities, particles.
// Mirrors: the OpenGL fixed-function pipeline used throughout GameRenderer / LevelRenderer.
//
// Constant buffer layout mirrors the matrices that the original sets via:
//   glMatrixMode(GL_PROJECTION) + gluPerspective(...)
//   glMatrixMode(GL_MODELVIEW)  + glTranslate/Rotate/Scale
//   glFogf / glFogi

cbuffer PerFrame : register(b0)
{
    float4x4 u_projection;   // Mirrors: GL_PROJECTION matrix
    float4x4 u_modelview;    // Mirrors: GL_MODELVIEW matrix
    float4x4 u_texture;      // Mirrors: GL_TEXTURE matrix (for cloud UV scroll)

    // Fog. Mirrors: glFogi(GL_FOG_MODE, ...) + glFogf(GL_FOG_START/END/DENSITY, ...)
    float4   u_fog_color;    // rgb = fog colour, a = unused
    float    u_fog_start;    // GL_FOG_START
    float    u_fog_end;      // GL_FOG_END
    float    u_fog_density;  // GL_FOG_DENSITY
    int      u_fog_mode;     // 0=none, 1=GL_LINEAR, 2=GL_EXP

    // Light texture offset — mirrors the tex2() call in the Tesselator
    // which encodes sky+block light into a 2D lookup coordinate.
    float2   u_light_uv_scale; // typically (1/16, 1/16)
    float2   u_light_uv_bias;
};

struct VS_INPUT
{
    float3 pos   : POSITION;   // Mirrors: Tesselator::vertex(x, y, z)
    float4 color : COLOR0;     // Mirrors: Tesselator::color(r, g, b, a)
    float2 uv0   : TEXCOORD0;  // Mirrors: Tesselator::vertexUV(u, v)
    float2 uv1   : TEXCOORD1;  // Mirrors: Tesselator::tex2() light map UV
    float3 normal: NORMAL;     // Mirrors: Tesselator::normal()
};

struct VS_OUTPUT
{
    float4 clip_pos  : SV_POSITION;
    float4 color     : COLOR0;
    float2 uv0       : TEXCOORD0;
    float2 uv1       : TEXCOORD1;
    float  fog_coord : TEXCOORD2; // eye-space Z for fog computation in PS
};

VS_OUTPUT main(VS_INPUT IN)
{
    VS_OUTPUT OUT;

    float4 world_pos  = mul(float4(IN.pos, 1.0), u_modelview);
    OUT.clip_pos      = mul(world_pos, u_projection);

    // Apply GL_TEXTURE matrix for cloud UV scrolling
    float4 uv0_t      = mul(float4(IN.uv0, 0.0, 1.0), u_texture);
    OUT.uv0           = uv0_t.xy;

    // Light map UV is passed through unchanged
    OUT.uv1           = IN.uv1 * u_light_uv_scale + u_light_uv_bias;

    OUT.color         = IN.color;

    // Eye-space depth for fog. Mirrors: GL uses eye-space Z automatically.
    OUT.fog_coord     = -world_pos.z; // positive in front of camera
    return OUT;
}
