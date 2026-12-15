uniform sampler2D SunDepth;
uniform vec3 SunMap;
float visibility(sampler2D atlas,vec3 mapSpec,vec3 p,float bias){
    vec2 st=(p.xz+p.y*vec2(1.18,.84))/mapSpec.x+.5;
    if(any(lessThan(st,vec2(0.)))||any(greaterThan(st,vec2(1.))))return 1.;
    float z=(p.y+bias)/mapSpec.y;
    vec2 texel=st*mapSpec.z-.5;
    vec2 f=fract(texel);
    vec2 q=(floor(texel)+.5)/mapSpec.z;
    vec2 dx=vec2(1./mapSpec.z,0.);
    float a=step(texture2D(atlas,q).r,z);
    float b=step(texture2D(atlas,q+dx).r,z);
    float c=step(texture2D(atlas,q+dx.yx).r,z);
    float d=step(texture2D(atlas,q+dx+dx.yx).r,z);
    return mix(mix(a,b,f.x),mix(c,d,f.x),f.y);
}
float sunlight(vec3 p){
    return visibility(SunDepth,SunMap,p,max(.105,SunMap.x/SunMap.z*1.58));
}
