#version 100
#ifdef GL_ES
precision highp float;
#endif
varying highp vec2 uv;
varying lowp vec4 tint;
varying highp vec3 world;
varying highp vec3 nrm;
uniform sampler2D Grass;
uniform sampler2D Rock;
uniform vec3 CamPos;
void main(){
 vec3 n=normalize(nrm);
 if(tint.a<0.9){
   vec3 eye=normalize(CamPos-world);
   float fresnel=pow(1.-max(0.,dot(n,eye)),3.);
   vec3 deep=vec3(.13,.28,.32);
   vec3 reflection=mix(vec3(.52,.64,.68),vec3(.81,.76,.66),.57);
   gl_FragColor=vec4(mix(deep,reflection,.24+fresnel*.50),.82);
   return;
 }
 vec3 grass=texture2D(Grass,uv*0.026).rgb;
 vec3 rock=texture2D(Rock,uv*0.035).rgb;
 float height=world.y;
 float strata=smoothstep(4.2,9.0,height+1.2*sin(world.x*.075+world.z*.043));
 float snow=smoothstep(20.5,25.,height)*(0.87+0.13*sin(world.x*.019+world.z*.031));
 float leaf=mix(0.0,1.0,smoothstep(1.15,1.52,tint.g/max(tint.r,.01)));
 vec3 albedo=mix(grass*vec3(.80,.91,.79),rock*vec3(.80,.84,.85),strata);
 albedo=mix(albedo,grass*vec3(.69,.88,.62),leaf);
 albedo=mix(albedo,vec3(.73,.75,.72),snow*.65)*tint.rgb;
 vec3 lightDir=normalize(vec3(-1.18,1.,-.84));
 float diffuse=max(dot(n,lightDir),0.);
 float ambient=0.42+0.25*max(n.y,0.);
 vec3 lit=albedo*(ambient+diffuse*.83);
 float distance=length(CamPos-world);
 float fog=1.-exp(-max(distance-27.,0.)*.0115);
 vec3 sky=mix(vec3(.55,.64,.72),vec3(.76,.68,.60),smoothstep(.12,.95,world.x*.004+world.z*.006));
 gl_FragColor=vec4(mix(lit,sky,clamp(fog,0.,.91)),1.);
}
