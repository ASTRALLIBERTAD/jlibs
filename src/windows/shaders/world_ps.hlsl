// crates/jlibs/src/windows/shaders/world.ps.hlsl
// Pixel shader for world geometry, sky, entities, particles.
//
// Two textures mirror the original two GL texture units:
//   unit 0 — terrain atlas / skin / sky texture (Textures::bindTexture)
//   unit 1 — light texture                      (turnOnLightLayer)

Texture2D    t_albedo   : register(t0); // Mirrors: GL texture unit 0
SamplerState s_albedo   : register(s0);

Texture2D    t_lightmap : register(t1); // Mirrors: GL texture unit 1 (light texture)
SamplerState s_lightmap : register(s1);

cbuffer PerFrame : register(b0)
{
    float4x4 u_projection;
    float4x4 u_modelview;
    float4x4 u_texture;
    float4   u_fog_color;
    float    u_fog_start;
    float    u_fog_end;
    float    u_fog_density;
    int      u_fog_mode;
    float2   u_light_uv_scale;
    float2   u_light_uv_bias;
};

cbuffer PerDraw : register(b1)
{
    // Mirrors: glColor4f — a per-draw-call global colour tint.
    // In the original, glColor4f sets a global colour that multiplies
    // all vertex colours. We replicate this with a constant.
    float4 u_tint_color;

    // Mirrors: glAlphaFunc(GL_GREATER, threshold)
    float  u_alpha_ref;

    // Which texture units are active:
    //   bit 0 = albedo enabled
    //   bit 1 = lightmap enabled
    uint   u_tex_flags;

    float2 _pad;
};

struct PS_INPUT
{
    float4 clip_pos  : SV_POSITION;
    float4 color     : COLOR0;
    float2 uv0       : TEXCOORD0;
    float2 uv1       : TEXCOORD1;
    float  fog_coord : TEXCOORD2;
};

float4 main(PS_INPUT IN) : SV_TARGET
{
    float4 col = IN.color * u_tint_color;

    // Sample albedo texture if enabled. Mirrors: glEnable(GL_TEXTURE_2D)
    if (u_tex_flags & 1u)
    {
        float4 tex = t_albedo.Sample(s_albedo, IN.uv0);
        col *= tex;
    }

    // Mirrors: glAlphaFunc(GL_GREATER, u_alpha_ref)
    if (col.a <= u_alpha_ref)
        discard;

    // Multiply by light texture if enabled.
    // Mirrors: turnOnLightLayer() — binding the 16x16 light texture to unit 1.
    if (u_tex_flags & 2u)
    {
        float4 light = t_lightmap.Sample(s_lightmap, IN.uv1);
        col.rgb *= light.rgb;
    }

    // Fog. Mirrors: glEnable(GL_FOG) with GL_LINEAR or GL_EXP mode.
    float fog_factor = 0.0;
    if (u_fog_mode == 1) // GL_LINEAR
    {
        fog_factor = saturate((u_fog_end - IN.fog_coord) / (u_fog_end - u_fog_start));
    }
    else if (u_fog_mode == 2) // GL_EXP
    {
        fog_factor = exp(-u_fog_density * IN.fog_coord);
        fog_factor = saturate(fog_factor);
    }
    col.rgb = lerp(u_fog_color.rgb, col.rgb, fog_factor);

    return col;
}
