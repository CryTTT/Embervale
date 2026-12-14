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
 if(mode>10.5){
    float centre=1.-abs(uv.x);
    float flare=smoothstep(.01,.7,centre)*smoothstep(0.,.72,uv.y);
    float tip=1.-smoothstep(.76,1.,uv.y);
    float fade=(.12+.88*centre)*(.08+.92*uv.y)*tip*color.a;
    if(fade<.027)discard;
    gl_FragColor=vec4(mix(c,vec3(1.,.99,.88),flare),min(1.,fade*1.8));
    return;
 }
 if(mode>7.5){
    // Warm environment highlights and brushed, imperfect steel. The
    // reflection changes continuously with the camera and the swing.
    n=faceforward(n,-eye,n);
    vec3 l=normalize(vec3(-1.18,1.,-.84));
    vec3 r=reflect(-eye,n);
    vec3 v=normalize(l+eye);
    float grain=texture2D(Stone,vec2(uv.x*.46,uv.y*2.)).g;
    float brush=texture2D(Oak,vec2(uv.x*1.62,uv.y*.18)).r;
    float nv=clamp(dot(eye,n),0.,1.);
    float nl=clamp(dot(l,n),0.,1.)*sunlight(p);
    float sky=smoothstep(-.24,.27,r.y+.12*(brush-.47));
    vec3 env=mix(vec3(.195,.149,.119),vec3(.642,.739,.82),sky);
    vec3 shine=vec3(.95,.73,.45)*pow(max(0.,dot(n,v)),48.)*nl;
    float band=.15*pow(max(0.,1.-abs(r.y-.02)),6.);
    if(mode<8.5){
       vec3 steel=c*(.38+.39*nl)+env*(.47+.24*nv)+band;
       steel*=.74+.29*grain+.19*brush;
       if(abs(uv.x)<.14 && uv.y>.24 && uv.y<.59){
           float diamond=abs(abs(uv.x)+abs(fract((uv.y-.24)*14.)-.5)*.26-.105);
           steel=mix(steel,vec3(.82,.65,.36),.88*(1.-smoothstep(.008,.027,diamond)));
       }
       c=steel+shine+vec3(.45,.50,.51)*pow(1.-nv,4.);
    }else if(mode<9.5){
       c=c*(.35+.58*nl+env)*(.55+.72*grain)+shine+band*vec3(1.2,1.,.69);
    }else{
       c=c*(.46+.54*nl+.38*sky)*(.62+brush*.76);
       c+=vec3(.173,.134,.123)*pow(1.-nv,3.);
    }
    gl_FragColor=vec4(c,1.);return;
 }
 if(mode>6.5){
    float h=uv.y;
    float noise=texture2D(Stone,fract(vec2(uv.x*.3+p.x,h*.58-Time*.83))).g;
    float flow=uv.x+.22*h*sin(13.*h-Time*8.+p.z);
    float heat=.86-abs(flow)*.86-h+noise*.74+.08*sin(Time*11.+p.z);
    if(heat<.17)discard;
    gl_FragColor=vec4(1.,.26+.74*smoothstep(.14,.89,heat),.64*smoothstep(.55,.98,heat),smoothstep(.17,.34,heat));return;
 }
 if(mode>5.5){
    float weave=texture2D(Oak,uv*1.72).g;
    c*=(.66+weave)*(.91+.17*sin(uv.x*27.+uv.y*1.1));
    vec2 f=vec2(abs(uv.x),uv.y);
    float crest=abs(f.x+abs(f.y-1.05)*.56-.301);
    float trim=min(abs(f.x-.47)-.021,abs(f.y-.154)-.02);
    trim=min(trim,crest-.031);
    trim=min(trim,max(abs(f.x-.065)-.038,abs(f.y-.99)-.32));
    float enamel=1.-smoothstep(-.009,.016,trim);
    c=mix(c,vec3(.71,.54,.287)*(.46+weave),enamel);
    c*=.72+.39*sunlight(p);
 }else if(mode>1.5){
    vec2 xy=abs(p.xz);
    if(mode<2.5){
       // Wide stone courses, ground-in dirt and small puddles use different
       // world scales. Continuous UVs keep derivatives valid at tile edges.
       mat2 skew=mat2(.9659,.2588,-.2588,.9659);
       vec2 q=skew*p.xz/4.85;
       vec3 paving=texture2D(Texture,q,-.62).rgb;
       vec3 grain=texture2D(Paving,q).rgb*2.-1.;
       vec2 slope=vec2(grain.x,-grain.y)*skew;
       vec3 bump=normalize(vec3(slope.x,grain.z,slope.y));
       vec3 lightDir=normalize(vec3(-1.18,1.,-.84));
       float light=max(dot(bump,lightDir),0.);
       vec2 patch=mat2(.436,.90,-.90,.436)*p.zx*.138;
       vec3 stains=mix(texture2D(Stone,patch+grain.xy*.012).rgb,texture2D(Stone,patch.yx*1.35).rgb,.57);
       float dirt=texture2D(Oak,mat2(.66,.75,-.75,.66)*p.xz*.082).r;
       float marble=dot(paving,vec3(.25,.65,.1));
       float damp=.35+.65*smoothstep(.25,.62,dirt*.63+stains.g*.47);
       float wet=smoothstep(.41,.55,.61*stains.g+.32*dirt+.10*marble);
       vec3 ground=mix(paving,vec3(marble),.74)*vec3(.88,.98,1.03);
       ground*=mix(.71,1.08,damp)*(.58+.69*light);
       float outer=max(xy.x,xy.y);
       float age=smoothstep(FireRadius-6.,FireRadius,outer+stains.r*1.43);
       ground=mix(ground,ground*vec3(.47,.53,.36),age);
       ground*=1.-.66*(1.-smoothstep(.4,1.09,length(vec2(min(xy.x,xy.y)-2.98,outer-FireRadius))));
       // A worn eight-point compass is inlaid into the centre. Grout and
       // scratches erode the bronze instead of painting over stone relief.
       float radius=length(p.xz);
       float angle=atan(p.z,p.x);
       float sector=abs(mod(angle+.392699,.785398)-.392699);
       vec2 local=radius*vec2(cos(sector),sin(sector));
       float edge=clamp(length(CamPos-p)*.00082,.006,.061);
       float spoke=abs(local.y)-min(local.x*.45,(3.84-local.x)*.233);
       float rose=1.-smoothstep(-edge,edge,spoke);
       float ring=min(abs(radius-4.54)-.048,abs(radius-4.17)-.039);
       ring=min(ring,abs(radius-1.28)-.066);
       float etch=1.-smoothstep(-edge,edge,ring);
       float ticks=(1.-smoothstep(.018,.035,abs(sin(angle*32.))*.11))*(1.-smoothstep(.084,.112,abs(radius-4.35)));
       float track=1.-smoothstep(.47,.51,abs(radius-4.32));
       float boundary=1.-smoothstep(.0,.07,abs(radius-7.15)-.04);
       ground*=1.-.37*track-.24*boundary;
       vec3 patina=mix(vec3(.29,.21,.115),vec3(.62,.48,.31),damp);
       float facet=step(.0,sin(angle*8.));
       float worn=smoothstep(.135,.4,marble+grain.x*.056)*(1.-.4*stains.b);
       ground=mix(ground,patina*(.48+.58*light+.14*facet),clamp(etch+.48*ticks+rose*(.35+.31*facet),0.,1.)*worn);
       float fr=pow(1.-clamp(dot(eye,bump),0.,1.),3.);
       float glint=pow(max(0.,dot(reflect(-lightDir,bump),eye)),36.);
       c*=ground*(1.-.19*wet);
       c+=vec3(.11,.16,.21)*fr*(.28+.76*wet);
       c+=vec3(.49,.39,.24)*glint*(.12+.72*wet);
    }else{
       vec3 wall=texture2D(Stone,uv*.285).rgb;
       if(mode<3.5){
         float damp=smoothstep(0.,1.55,p.y+wall.r*.8);
         c*=mix(wall,vec3(dot(wall,vec3(.3,.6,.1))),.52)*vec3(1.06,1.11,1.16)*(.63+.57*damp);
         float patina=texture2D(Oak,vec2(p.x+p.z,-p.y)*.084).g;
         c*=vec3(.65,.68,.67)+.68*patina;
         c+=vec3(.11,.14,.17)*pow(1.-abs(dot(n,eye)),4.);
       }else if(mode<4.5){
         c*=texture2D(Oak,uv.yx*.34).rgb*vec3(1.15,.91,.78);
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
    c*=mix(vec3(.54,.67,.83),vec3(1.23,1.1,.915),sun*facing);
    vec2 folded=vec2(min(xy.x,xy.y),max(xy.x,xy.y));
    float d=length(vec3(folded-vec2(2.98,FireRadius),p.y-1.73));
    float fire=(.94+.06*sin(Time*9.+p.x*.35))*max(0.,1.-d*.26)/(1.+d*d);
    c+=vec3(1.25,.49,.105)*fire*(.32+c);
 }else if(mode>.01){
    c+=vec3(.72,.8,.91)*pow(1.-max(0.,dot(n,eye)),4.)*mode*.41;
    if(p.y>1.1 && p.y<2.9 && max(abs(p.x),abs(p.z))>FireRadius-.35 && color.r>.63 && color.g<.79)
       c=vec3(1.,.35+.56*color.g,.055);
 }
 float fog=1.-exp(-max(length(CamPos-p)-5.,0.)*.013*HazeOn);
 float glow=pow(max(0.,dot(-eye,normalize(vec3(-1.18,1.,-.84)))),4.);
 vec3 haze=mix(vec3(.44,.51,.57),vec3(.92,.71,.49),glow);
 c+=vec3(.086,.046,.011)*glow;
 c=c*(1.18-.14*c);
 c=max(vec3(0.),c-.028);
 gl_FragColor=vec4(mix(c,haze,fog),color.a);
}
