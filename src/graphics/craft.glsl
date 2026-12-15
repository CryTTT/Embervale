// Coordinates are local to each face. A carried piece and a placed piece
// have the same boards, joinery and edging at their respective scales.
uniform sampler2D Flagstone;
float band(float d, float radius, float aa) {
    return 1.-smoothstep(radius-aa,radius+aa,abs(d));
}
vec3 crafted(vec3 p, vec3 n, vec3 eye, vec2 face, float mode) {
    bool island=mode>14.5;
    bool wall=abs(n.y)<.5;
    vec2 size=island ? (wall?vec2(8.,4.):vec2(8.)) : vec2(1.);
    vec2 st=face*size;
    vec2 f=fract(st);
    vec2 dist=min(f,1.-f);
    float edge=min(dist.x,dist.y);
    float aa=clamp(length(CamPos-p)*.0016,.003,.085);
    float seam=band(edge,.010,aa);
    float lip=band(edge-.023,.010,aa);
    vec2 boundary=min(st,size-st);
    vec3 albedo;
    if(mode<12.5 || island){
        vec2 q=st*.244;
        vec3 stone=texture2D(Flagstone,q,-.41).rgb;
        vec3 slope=texture2D(Paving,q).rgb*2.-1.;
        vec3 grit=texture2D(Stone,st*.164).rgb;
        float weather=texture2D(Oak,st.yx*.12).r;
        float tile=fract(dot(floor(st),vec2(.1631,.313)));
        float rough=clamp(.63-.54*slope.g+.14*slope.r-.26*weather,0.,1.);
        vec3 desat=vec3(dot(stone,vec3(.24,.66,.10)));
        albedo=mix(stone,desat,.69)*vec3(.96,1.,1.025);
        albedo*=mix(.88,1.04,tile)*(.82+.49*rough);
        albedo*=.80+.36*grit.g;
        if(island && wall){
            // Recessed limestone panels, a heavy coping and mossy footings.
            float y=st.y;
            float rib=abs(fract(st.x*.5)-.5)*2.;
            float arch=length(vec2(rib,max(0.,y-2.45)));
            float panel=(1.-smoothstep(.69,.73,arch))*smoothstep(.35,.475,y);
            float casing=band(arch-.8,.083,aa)*smoothstep(.33,.48,y);
            float endcap=1.-smoothstep(.30,.36,boundary.x);
            float cornice=1.-smoothstep(.23,.27,boundary.y);
            float framing=max(max(cornice,endcap),casing);
            vec3 brick=texture2D(Stone,st*vec2(.265,-.29)).rgb;
            brick=mix(brick,vec3(dot(brick,vec3(.3,.6,.1))),.64);
            brick*=vec3(.95,1.05,1.13);
            albedo=mix(brick*(.92-.37*panel),albedo*1.12,framing);
            albedo*=1.-.46*band(arch-.69,.024,aa);
            albedo*=1.-.40*band(y-3.68,.07,aa);
            albedo=mix(albedo,vec3(.16,.205,.113),.74*(1.-smoothstep(.15,.83,y-grit.g*.6)));
            seam*=.28;
        }else if(island){
            // A worn bronze perimeter with one mark per build cell.
            float margin=min(boundary.x,boundary.y);
            float tick=band(min(dist.x,dist.y),.012,aa);
            float bronze=max(band(margin-.135,.023,aa),tick*(1.-smoothstep(.20,.25,margin)));
            bronze=max(bronze,band(margin-.061,.012,aa));
            albedo*=.83+.17*smoothstep(.12,.26,margin);
            albedo=mix(albedo,vec3(.81,.60,.32)*(.68+grit.r*.64),bronze);
        }
        albedo+=vec3(.13,.152,.171)*pow(1.-abs(dot(n,eye)),4.)*(.6+.4*rough);
    }else{
        // Bevelled boards with dark end grain and hammered iron nail heads.
        vec2 boards=vec2(st.x,st.y*4.);
        vec2 saw=fract(boards);
        float gap=band(min(saw.y,1.-saw.y),.044,aa*3.);
        float plank=fract(.326*floor(boards.y));
        vec2 grainUv=st.yx*vec2(.85,.37)+vec2(.092,.14);
        vec3 grain=texture2D(Oak,grainUv,-.55).rgb;
        float wear=texture2D(Stone,st*.392).g;
        float nail=length(vec2(dist.x-.076,(saw.y-.5)*.25));
        albedo=grain*vec3(.93,.85,.73)*(.87+.31*plank)*(.89+.27*wear);
        albedo*=1.-.56*gap;
        albedo+=.076*band(saw.y-.08,.037,aa*3.);
        albedo=mix(albedo,vec3(.112,.126,.132)+.20*band(nail,.008,aa),band(nail,.019,aa));
        if(mode>13.5){
            float line=min(abs(dist.x-.219),abs(dist.y-.219));
            float braid=.71+.17*sin((st.x+st.y+line)*217.)+.22*wear;
            albedo*=.72-.33*band(line,.051,aa);
            albedo=mix(albedo,vec3(.82,.666,.403)*braid,band(line,.031,aa));
        }
    }
    float fade=1.-smoothstep(.025,.08,aa);
    albedo*=1.-seam*.52*fade;
    albedo+=lip*mix(.037,.11,step(f.x+f.y,1.))*fade;
    return albedo;
}
