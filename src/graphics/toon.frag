#version 100
#ifdef GL_ES
precision highp float;
#endif
varying highp vec2 uv;
varying lowp vec4 color;
varying highp vec3 v_world;
varying highp vec4 v_normal;
uniform sampler2D Texture;
uniform sampler2D Stone;
uniform sampler2D Oak;
uniform sampler2D Paving;
uniform vec3 CamPos;
uniform float HazeOn;
uniform float Time;
uniform sampler2D SunDepth;
uniform sampler2D Cast;
uniform float Deck;
float silhouette(vec3 p) {
    vec2 st=(p.xz+(p.y-Deck)*vec2(1.18,.84))/54.+.5;
    vec2 du=vec2(.64, .42)/1536.;
    float a=texture2D(Cast,st-du).r + texture2D(Cast,st+du).r;
    vec2 dv=vec2(-du.y,du.x);
    float b=texture2D(Cast,st-dv).r + texture2D(Cast,st+dv).r;
    return (a+b)*.25;
}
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
void main(){
 vec3 p=v_world;
 vec3 eye=normalize(CamPos-p);
 float mode=v_normal.w;
 vec3 c=color.rgb;
 vec3 n=normalize(v_normal.xyz+vec3(0.,.00001,0.));
 if(mode>6.5){
    float h=uv.y;
    float noise=texture2D(Stone,fract(vec2(uv.x*.3+p.x,h*.58-Time*.83))).g;
    float flow=uv.x+.22*h*sin(13.*h-Time*8.+p.z);
    float heat=.86-abs(flow)*.86-h+noise*.74+.08*sin(Time*11.+p.z);
    if(heat<.17)discard;
    gl_FragColor=vec4(1.,.26+.74*smoothstep(.14,.89,heat),.64*smoothstep(.55,.98,heat),smoothstep(.17,.34,heat));return;
 }
 if(mode>5.5){
    c*=.5+texture2D(Oak,fract(uv)).g;
    if(abs(uv.x)>.42)c+=vec3(.21,.13,.045);
 }else if(mode>1.5){
    vec2 xy=abs(p.xz);
    if(mode<2.5){
       vec2 q=p.xz/3.65;
       vec3 paving=texture2D(Texture,fract(q)).rgb;
       vec3 grain=texture2D(Paving,fract(q)).rgb*2.-1.;
       vec3 bump=normalize(vec3(grain.x,grain.z,-grain.y));
       float wet=texture2D(Stone,fract(.86*q.yx)).g*.5+texture2D(Oak,fract(.22*q)).g;
       float grey=dot(paving,vec3(.25,.65,.1));
       float light=clamp(dot(bump,normalize(vec3(-.42,.78,-.38))),0.,1.);
       c*=mix(paving,vec3(grey),.66)*vec3(1.,1.06,1.13)*(.68+.63*light)*(.76+.36*wet);
       float reflection=pow(1.-clamp(dot(eye,bump),0.,1.),3.);
       c+=vec3(.18,.24,.29)*reflection*wet;
       float outer=max(xy.x,xy.y);
       float dirt=texture2D(Oak,fract(p.xz*.048+grain.xy*.007)).r;
       c*=mix(.76,1.12,smoothstep(.18,.53,dirt));
       c*=1.-.57*smoothstep(FireRadius-3.4,FireRadius+.7,outer+wet*.46);
       c*=1.-.66*(1.-smoothstep(.38,.95,length(vec2(min(xy.x,xy.y)-2.98,outer-FireRadius))));
       float ring=abs(length(p.xz)-3.75);
       c*=1.-.37*(1.-smoothstep(.03,.062,ring))*wet;
    }else{
       vec3 wall=texture2D(Stone,fract(uv*.33)).rgb;
       if(mode<3.5){
         float damp=smoothstep(0.,1.55,p.y+wall.r*.8);
         c*=mix(wall,vec3(dot(wall,vec3(.3,.6,.1))),.52)*vec3(1.06,1.11,1.16)*(.63+.57*damp);
         float patina=texture2D(Oak,fract(vec2(p.x+p.z,-p.y)*.084)).g;
         c*=vec3(.65,.68,.67)+.68*patina;
         c+=vec3(.11,.14,.17)*pow(1.-abs(dot(n,eye)),4.);
       }else if(mode<4.5){
         c*=texture2D(Oak,fract(uv.yx*.34)).rgb*vec3(1.15,.91,.78);
       }else{
         c*=vec3(.24,.23,.21)+wall*.21;
       }
    }
    float sun=sunlight(p);
    if(abs(p.y-Deck)<.16 && n.y>.7) {
        float occlusion=silhouette(p);
        c*=1.-.26*occlusion;
        sun*=1.-occlusion;
    }
    float facing=mode<2.5?1.:smoothstep(-.08,.54,dot(n,normalize(vec3(-1.18,1.,-.84))));
    c*=mix(vec3(.52,.63,.75),vec3(1.31,1.15,.93),sun*facing);
    vec2 folded=vec2(min(xy.x,xy.y),max(xy.x,xy.y));
    float d=length(vec3(folded-vec2(2.98,FireRadius),p.y-1.73));
    float fire=(.94+.06*sin(Time*9.+p.x*.35))*max(0.,1.-d*.26)/(1.+d*d);
    c+=vec3(1.25,.49,.105)*fire*(.32+c);
 }else if(mode>.01){
    c+=vec3(.72,.8,.91)*pow(1.-max(0.,dot(n,eye)),4.)*mode*.41;
    if(p.y>1.1 && p.y<2.9 && max(abs(p.x),abs(p.z))>FireRadius-.35 && color.r>.63 && color.g<.79)
       c=vec3(1.,.35+.56*color.g,.055);
 }
 float fog=1.-exp(-max(length(CamPos-p)-5.,0.)*.018*HazeOn);
 c=c*(1.18-.14*c);
 c=max(vec3(0.),c-.028);
 gl_FragColor=vec4(mix(c,vec3(.48,.54,.56),fog),color.a);
}
