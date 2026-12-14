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

uniform sampler2D SunDepth;
uniform float FireRadius;
float sunlight(vec3 p){
 vec2 st=(p.xz+p.y*vec2(1.18,.84))/64.+.5;
 if(any(lessThan(st,vec2(0.)))||any(greaterThan(st,vec2(1.))))return 1.;
 float z=(p.y+.105)/12.75;
 vec2 texel=st*2048.-.5;
 vec2 f=fract(texel);
 vec2 q=(floor(texel)+.5)/2048.;
 vec2 dx=vec2(1./2048.,0.);
 float a=step(texture2D(SunDepth,q).r,z);
 float b=step(texture2D(SunDepth,q+dx).r,z);
 float c=step(texture2D(SunDepth,q+dx.yx).r,z);
 float d=step(texture2D(SunDepth,q+dx+dx.yx).r,z);
 return mix(mix(a,b,f.x),mix(c,d,f.x),f.y);
}
uniform float Metal;
void main(){
 vec3 base=texture2D(Texture,uv).rgb;
 vec3 n=normalize(N);
 vec3 v=normalize(Eye-P);
 vec3 l=normalize(vec3(-1.18,1.,-.84));
 vec3 h=normalize(v+l);
 float nv=max(dot(n,v),.001);
 float nl=max(dot(n,l),0.);
 float nh=max(dot(n,h),0.);
 float vh=max(dot(v,h),0.);
 float sun=sunlight(P);
 float metal=Metal*(1.-smoothstep(.045,.21,max(base.r,base.g)-base.b));
 float rough=mix(.77,.36,metal);
 float r2=pow(rough,4.);
 float denom=nh*nh*(r2-1.)+1.;
 float D=r2/(3.14159*denom*denom);
 float k=(rough+1.)*(rough+1.)*.125;
 float G=nv/(nv*(1.-k)+k)*nl/(nl*(1.-k)+k);
 vec3 albedo=base*base;
 vec3 F0=mix(vec3(.038),albedo,metal);
 vec3 F=F0+(1.-F0)*pow(1.-vh,5.);
 vec3 spec=D*G*F/max(.001,4.*nv*nl);
 vec3 sky=mix(vec3(.31,.26,.23),vec3(.67,.82,1.11),n.y*.5+.5);
 vec3 lit=albedo*(sky+.24*nv);
 lit+=vec3(1.,.78,.51)*(albedo*.94+spec*2.7)*nl*sun;
 float edge=pow(1.-nv,3.);
 float env=smoothstep(-.35,.7,reflect(-v,n).y);
 lit+=(.035+F0)*env*(.3+metal*.64)+edge*vec3(.12,.19,.27);
 vec2 a=abs(P.xz);
 vec2 d=vec2(min(a.x,a.y),max(a.x,a.y))-vec2(2.98,FireRadius);
 lit+=vec3(1.5,.49,.09)*base/(1.+dot(d,d));
 lit+=Hit*(.32+edge)*vec3(1.,.45,.21);
 lit=sqrt(lit/(lit+.85));
 gl_FragColor=vec4(lit,1.);
}
