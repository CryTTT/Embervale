#version 100
precision highp float;

varying lowp vec2 uv;
varying lowp vec4 color;
varying highp vec3 v_world;
varying highp vec4 v_normal;

uniform sampler2D Texture;
uniform vec3 CamPos;
uniform float HazeOn;
uniform float Time;

float hash21(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    float a = hash21(i);
    float b = hash21(i + vec2(1.0, 0.0));
    float c = hash21(i + vec2(0.0, 1.0));
    float d = hash21(i + vec2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

void main() {
    vec4 tex = texture2D(Texture, max(uv, vec2(0.0)));
    vec4 base = color * tex;
    vec3 rgb = base.rgb;

    // 1. Wind Waker stylized water moat (tagged with uv.x < -1.5)
    if (uv.x < -1.5) {
        vec2 wp = v_world.xz * 0.52;
        float w1 = vnoise(wp + vec2(Time * 0.22, Time * 0.14));
        float w2 = vnoise(wp * 1.9 - vec2(Time * 0.18, -Time * 0.25));
        float ripple = abs(w1 - w2);
        float foam_web = smoothstep(0.09, 0.015, ripple);
        float glint = smoothstep(0.76, 0.90, w1 * 0.6 + w2 * 0.4);
        float r_dist = length(v_world.xz);
        float shore = smoothstep(0.55, 0.05, abs(r_dist - 12.35)) + smoothstep(0.55, 0.05, abs(r_dist - 17.0));
        vec3 deep_aqua = vec3(0.13, 0.56, 0.80);
        vec3 bright_aqua = vec3(0.26, 0.74, 0.92);
        rgb = mix(deep_aqua, bright_aqua, smoothstep(0.35, 0.70, w1));
        rgb = mix(rgb, vec3(0.88, 0.98, 1.0), clamp(foam_web * 0.62 + glint * 0.45 + shore * 0.75, 0.0, 1.0));
    } else if (HazeOn > 0.5) {
        // 2. Painterly world-space surface detail (meadows, drifting cloud shadows, and castle stonework)
        bool is_textured_floor = (uv.x > 0.001 || uv.y > 0.001) && (uv.x >= 0.0);
        if (!is_textured_floor) {
            vec3 N = normalize(v_normal.xyz + vec3(0.0, 0.0001, 0.0));
            // Drifting soft cloud-shadow dappled light across the valley
            float cloud_shadow = smoothstep(-0.3, 0.65,
                sin(v_world.x * 0.11 + Time * 0.24) * cos(v_world.z * 0.11 + Time * 0.17));
            bool is_green = (rgb.g > rgb.r * 1.05) && (rgb.g > rgb.b * 1.05);
            if (is_green && v_world.y < 12.0) {
                float blade_noise = vnoise(v_world.xz * 1.15);
                rgb *= 0.90 + 0.18 * blade_noise;
                rgb *= 0.91 + 0.11 * cloud_shadow;
            } else if (v_normal.w > 0.05 && v_normal.w < 0.20 && v_world.y < 14.0) {
                // Castle limestone block grain + mossy base weathering
                vec2 st = vec2(v_world.x + v_world.z, v_world.y * 1.6);
                float course = smoothstep(0.04, 0.12, abs(fract(st.y * 0.95) - 0.5));
                float grain = vnoise(v_world.xz * 1.4 + v_world.y * 0.9);
                rgb *= (0.92 + 0.08 * course) * (0.93 + 0.11 * grain);
                float moss = smoothstep(1.1, 0.15, v_world.y) * smoothstep(0.42, 0.72, grain);
                rgb = mix(rgb, vec3(0.32, 0.54, 0.30), moss * 0.28 * step(10.2, length(v_world.xz)));
            }
        }
    }

    // 3. View-dependent BotW Fresnel rim highlight
    if (v_normal.w > 0.01) {
        vec3 N = normalize(v_normal.xyz);
        vec3 V = normalize(CamPos - v_world);
        float ndv = clamp(dot(N, V), 0.0, 1.0);
        float rim = pow(1.0 - ndv, 2.8) * v_normal.w;
        vec3 sun_dir = normalize(vec3(-0.46976, 0.81959, -0.32983));
        float sun_side = smoothstep(-0.25, 0.65, dot(N, sun_dir));
        rgb += vec3(1.0, 0.95, 0.80) * rim * (0.35 + 0.70 * sun_side);
    }

    // 4. Sky-matched atmospheric horizon haze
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
