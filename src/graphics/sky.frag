#version 100
precision highp float;
varying highp vec3 direction;
uniform sampler2D Texture;
uniform float Wind;

float cloud(vec2 p) {
    return texture2D(Texture, (fract(p)*512.0+0.5)/513.0).r;
}

void main() {
    vec3 d = normalize(direction);
    float h = max(d.y,0.0);
    vec3 sun = normalize(vec3(-0.55,0.56,-1.0));
    float light = max(0.0,dot(sun,d));
    vec3 horizon = vec3(1.0,0.896,0.757);
    vec3 sky = mix(horizon,vec3(0.44,0.785,0.92),smoothstep(0.0,0.37,h));
    sky = mix(sky,vec3(0.125,0.388,0.735),smoothstep(0.23,1.04,h));
    sky += vec3(0.30,0.155,0.034)*pow(light,9.0);
    sky += vec3(0.48,0.37,0.17)*pow(light,115.0);
    sky = mix(sky,vec3(1.0,0.993,0.862),smoothstep(0.99875,0.9990,light));

    // Project onto a gently curved layer. No pole or cylindrical seam.
    vec2 p = d.xz*0.21/(h+0.125) + vec2(Wind,0.2*Wind);
    float body = cloud(p)*0.83 + cloud(2.25*p-vec2(Wind,0.0))*0.17;
    float shade = cloud(p+vec2(0.004,0.014));
    float cover = smoothstep(0.525,0.610,body)*smoothstep(0.04,0.22,h);
    vec3 vapor = mix(vec3(0.69,0.786,0.92),vec3(1.0,0.99,0.946),
                     smoothstep(-0.10,0.08,body-shade+0.03));
    vapor += vec3(0.12,0.073,0.04)*pow(light,6.0);
    float wisps = smoothstep(0.50,0.74,cloud(p*vec2(0.65,3.2)+0.38))*0.20;
    sky = mix(sky,vec3(1.),wisps*smoothstep(0.1,0.42,h));
    gl_FragColor = vec4(mix(sky,vapor,cover*0.97),1.0);
}
