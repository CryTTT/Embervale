#version 100
#ifdef GL_ES
precision highp float;
#endif
varying highp vec2 uv;
varying lowp vec4 tint;
varying highp vec3 world;
varying highp vec4 surface;
uniform sampler2D Grass;
uniform sampler2D Rock;
// @sunlight
uniform sampler2D Cast;
uniform sampler2D Relief;
uniform vec3 HillMap;
uniform float Deck;
uniform vec3 CamPos;
uniform float Clock;
uniform float Courtyard;

void main(){
    vec3 n=normalize(surface.xyz);
    vec3 l=normalize(vec3(-1.18,1.,-.84));
    vec3 v=normalize(CamPos-world);
    float dist=length(CamPos-world);
    vec3 lit;
    if(surface.w>2.5){
        vec2 flow=world.xz*.12+vec2(.021,-.009)*Clock;
        vec2 ripple=texture2D(Rock,flow).rg-texture2D(Rock,flow.yx*1.41).gr;
        n=normalize(n+vec3(ripple.x,0.,ripple.y)*.33);
        float fresnel=pow(1.-max(0.,dot(n,v)),3.);
        lit=mix(vec3(.105,.234,.25),vec3(.60,.72,.81),.18+fresnel*.68);
        lit+=vec3(.95,.76,.57)*pow(max(0.,dot(reflect(-l,n),v)),50.);
    }else if(surface.w>1.5){
        // The outer edge of each folded bough breaks into patches of needles.
        vec2 fringe=vec2(uv.x*3.8,uv.y*1.43)+world.xz*.17+world.y*.13;
        float fleck=texture2D(Grass,fringe).g;
        float taper=abs(uv.x-.5)*1.1+uv.y;
        float tooth=sin(uv.x*91.+world.y*2.)*.5+.5;
        if(taper>1.08+.14*(fleck-.46)+.13*tooth)discard;
        float warmth=max(0.,dot(n,l));
        float through=pow(max(0.,dot(-v,l)),3.);
        lit=tint.rgb*(vec3(.49,.55,.59)+vec3(1.06,.93,.63)*warmth);
        lit*=(.76+.42*fleck+.115*tooth)*(.76+.41*uv.y);
        lit+=vec3(.092,.088,.046)*through*uv.y;
    }else if(surface.w>.5){
        float mottling=texture2D(Grass,uv).g;
        float rim=pow(1.-abs(dot(n,v)),3.);
        lit=tint.rgb*(.49+.32*mottling+.58*max(0.,dot(n,l)))+rim*.029;
    }else{
        if(max(abs(world.x),abs(world.z)) < Courtyard) discard;
        // Combine two unrelated scales to break up the tiling in the foreground.
        vec2 st=uv*.045;
        vec2 rot=mat2(.8,.6,-.6,.8)*uv*.197;
        vec3 lawn=texture2D(Grass,st).rgb;
        vec3 blades=texture2D(Grass,rot).rgb;
        vec3 stone=texture2D(Rock,uv*.082).rgb;
        if(n.y<.78){
            vec2 face=vec2(abs(n.x)>abs(n.z)?world.z:world.x,-world.y);
            stone=mix(stone,texture2D(Rock,face*.059).rgb,1.-smoothstep(.33,.78,n.y));
        }
        float patch=texture2D(Rock,st*.48).r;
        float cliffs=smoothstep(.14,.58,1.-n.y+(world.y-4.)*.041+patch*.27);
        vec3 grade=mix(lawn,blades,.32);
        vec3 moss=mix(grade,vec3(dot(grade,vec3(.22,.66,.12))),.33)*vec3(.78,1.02,.83);
        moss*=.81+blades.r*.48+patch*.29;
        vec3 albedo=mix(moss,stone*vec3(.82,.85,.88),cliffs);
        float snow=smoothstep(17.,23.,world.y+patch*5.-(1.-n.y)*12.);
        albedo=mix(albedo,vec3(.75,.79,.83)*(.83+stone.r*.29),.86*snow);
        vec2 du=vec2(.0018,0.);
        vec2 bump=vec2(texture2D(Grass,rot+du).g,texture2D(Grass,rot+du.yx).g)-blades.gg;
        n=normalize(n-vec3(bump.x,0.,bump.y)*1.85*(1.-cliffs));
        float sun=max(0.,dot(n,l));
        if(dot(world.xz,world.xz)>400.){
            float daylight=visibility(Relief,HillMap,world,.52);
            sun*=.18+.82*daylight;
            albedo*=.85+.15*daylight;
        }
        if(Courtyard<.5 && max(abs(world.x),abs(world.z))<32.){
            sun*=sunlight(world);
            vec2 st=(world.xz+(world.y-Deck)*vec2(1.18,.84))/54.+.5;
            if(abs(world.y-Deck)<.16 && all(lessThan(abs(st-.5),vec2(.5)))){
                float shade=texture2D(Cast,st).r;
                sun*=1.-shade;
                albedo*=1.-.22*shade;
            }
        }
        lit=albedo*(vec3(.39,.48,.59)+vec3(1.13,.94,.70)*sun);
        lit+=vec3(.13,.14,.14)*pow(max(0.,dot(n,normalize(v+l))),17.)*patch;
    }
    float fog=1.-exp(-max(dist-17.,0.)*.013);
    vec3 horizon=mix(vec3(.49,.59,.67),vec3(.77,.71,.60),pow(max(0.,dot(-v,l)),4.));
    gl_FragColor=vec4(mix(lit,horizon,min(.94,fog)),1.);
}
