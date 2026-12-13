#version 100
precision highp float;

varying lowp vec2 uv;
varying lowp vec4 color;
varying highp vec3 v_world;
varying highp vec4 v_normal;

uniform sampler2D Texture;
uniform vec3 CamPos;
uniform float HazeOn;

void main() {
    vec4 tex = texture2D(Texture, max(uv, vec2(0.0)));
    vec4 base = color * tex;
    vec3 rgb = base.rgb;

    if (v_normal.w > 0.01) {
        vec3 N = normalize(v_normal.xyz);
        vec3 V = normalize(CamPos - v_world);
        float ndv = clamp(dot(N, V), 0.0, 1.0);
        float rim = pow(1.0 - ndv, 3.0) * v_normal.w;
        vec3 sun_dir = normalize(vec3(-0.46976, 0.81959, -0.32983));
        float sun_side = smoothstep(-0.2, 0.6, dot(N, sun_dir));
        rgb += vec3(1.0, 0.94, 0.78) * rim * (0.35 + 0.65 * sun_side);
    }

    if (HazeOn > 0.5) {
        vec3 to_p = v_world - CamPos;
        float dist = length(to_p.xz);
        float haze = clamp((dist - 16.0) / 58.0, 0.0, 0.62);
        vec3 sun_dir = normalize(vec3(-0.46976, 0.81959, -0.32983));
        float sun_amt = clamp(dot(normalize(to_p + vec3(0.0, 0.001, 0.0)), sun_dir) * 0.5 + 0.5, 0.0, 1.0);
        vec3 sky_haze = mix(vec3(0.71, 0.85, 0.93), vec3(1.0, 0.896, 0.757), sun_amt * 0.42);
        rgb = mix(rgb, sky_haze, haze);
    }

    gl_FragColor = vec4(rgb, base.a);
}
