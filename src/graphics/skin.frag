#version 120
varying vec3 P;
varying vec3 N;
varying vec2 uv;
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
 vec2 st=clamp(uv,vec2(.001),vec2(.999))*vec2(1.,.5);
 vec4 coat=texture2D(Texture,st);
 if(coat.a<.35)discard;
 vec3 base=coat.rgb;
 vec4 surface=texture2D(Texture,st+vec2(0.,.5));
 vec3 n=normalize(N);
 // Reconstruct a cotangent frame after skinning. Account for the Blender
 // to texture-space V flip, including on mirrored UV islands.
 vec3 aX=dFdx(P);
 vec3 aY=dFdy(P);
 vec2 bX=dFdx(uv);
 vec2 bY=dFdy(uv);
 vec3 t=cross(aY,n)*bX.x+cross(n,aX)*bY.x;
 vec3 b=cross(aY,n)*bX.y+cross(n,aX)*bY.y;
 float inv=inversesqrt(max(max(dot(t,t),dot(b,b)),1.e-16));
 vec3 bump=surface.rgb*2.-1.;
 n=normalize(n*max(.22,bump.z)+.92*(t*bump.x-b*bump.y)*inv);
 vec3 v=normalize(Eye-P);
 vec3 l=normalize(vec3(-1.18,1.,-.84));
 vec3 h=normalize(v+l);
 float nv=max(dot(n,v),.001);
 float nl=max(dot(n,l),0.);
 float nh=max(dot(n,h),0.);
 float vh=max(dot(v,h),0.);
 float sun=sunlight(P);
 float gloss=smoothstep(.04,.81,surface.a);
 float metal=Metal*(1.-smoothstep(.05,.26,max(base.r,base.g)-base.b))*(.44+.56*gloss);
 float rough=clamp(.82-.29*metal-.22*gloss,.27,.84);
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
 vec3 lit=albedo*(sky*.94+.29*nv);
 lit+=vec3(1.,.78,.51)*(albedo*.94+spec*2.7)*nl*sun;
 float edge=pow(1.-nv,3.);
 float env=smoothstep(-.35,.7,reflect(-v,n).y);
 vec3 reflected=reflect(-v,n);
 float rim=pow(clamp(dot(reflected,normalize(vec3(1.,.5,.65))),0.,1.),12.);
 vec3 fill=mix(vec3(.19,.14,.1),vec3(.7,.87,1.14),env);
 lit+=(.016+F0)*fill*(.15+metal*.64)+edge*vec3(.08,.135,.18);
 lit+=vec3(.58,.75,.93)*(metal+.08)*rim*(.28+.72*gloss);
 vec2 a=abs(P.xz);
 vec2 d=vec2(min(a.x,a.y),max(a.x,a.y))-vec2(2.98,FireRadius);
 lit+=vec3(1.5,.49,.09)*(base+.15*metal)/(1.+dot(d,d));
 lit+=vec3(.68,.38,.16)*pow(max(0.,dot(n,normalize(vec3(.92,.56,-.83)))),4.)*(.03+.24*edge+metal*.14);
 lit+=Hit*(.32+edge)*vec3(1.,.45,.21);
 lit=sqrt(lit/(lit+.85));
 gl_FragColor=vec4(lit,1.);
}
