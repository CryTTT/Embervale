#version 100
#ifdef GL_ES
precision highp float;
#endif
varying highp vec3 direction;
uniform sampler2D Texture;
void main(){
 vec3 d=normalize(direction);
 vec2 uv=vec2(0.5+atan(d.x,-d.z)/6.2831853,0.5-asin(clamp(d.y,-1.0,1.0))/3.14159265);
 vec3 c=texture2D(Texture,uv).rgb;
 c=mix(c,vec3(dot(c,vec3(.23,.68,.09))),.45);
 c=c*vec3(.67,.75,.78)+vec3(.035,.053,.064);
 gl_FragColor=vec4(c,1.0);
}
