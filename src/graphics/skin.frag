#version 100
#ifdef GL_ES
precision highp float;
#endif
varying highp vec3 P;
varying highp vec3 N;
varying lowp vec2 uv;
uniform sampler2D Texture;
uniform vec3 Eye;
uniform float Hit;

void main() {
    vec3 base = texture2D(Texture,uv).rgb;
    vec3 n=normalize(N);
    vec3 v=normalize(Eye-P);
    vec3 light=normalize(vec3(-0.5,0.84,0.32));
    float diffuse=max(dot(light,n),0.0);
    vec3 sky=mix(vec3(0.34,0.27,0.24),vec3(0.66,0.79,1.0),n.y*0.5+0.5);
    vec3 lit=base*(sky*0.86+vec3(1.0,0.91,0.78)*diffuse*0.78+0.36*max(dot(v,n),0.0));
    float gloss=pow(max(dot(normalize(light+v),n),0.0),32.0);
    float rim=pow(1.0-clamp(dot(n,v),0.0,1.0),3.0);
    lit+=gloss*vec3(0.22,0.2,0.18)+rim*vec3(0.14,0.19,0.27);
    lit+=vec3(.08,.085,.095)*smoothstep(.04,.32,length(base));
    vec2 a=abs(P.xz);
    vec2 d=vec2(min(a.x,a.y),max(a.x,a.y))-vec2(2.98,10.56);
    lit+=vec3(.82,.32,.09)*base/(1.+dot(d,d));
    gl_FragColor=vec4(mix(lit,vec3(1.0,0.41,0.25),Hit),1.0);
}
