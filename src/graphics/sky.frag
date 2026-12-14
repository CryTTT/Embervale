#version 100
#ifdef GL_ES
precision highp float;
#endif
varying highp vec3 direction;
uniform sampler2D Texture;
uniform sampler2D Clouds;
uniform float Clock;
void main(){
    vec3 d=normalize(direction);
    float longitude=atan(d.x,-d.z)/6.2831853;
    float elevation=asin(clamp(d.y,-1.,1.))/3.14159265;
    vec3 sun=normalize(vec3(-1.18,1.,-.84));
    float facing=max(0.,dot(d,sun));
    vec2 uv=vec2(fract(.517+longitude),.5-elevation*1.28);
    vec3 hills=texture2D(Texture,uv).rgb;
    float high=smoothstep(.56,.69,d.y);
    float luma=dot(hills,vec3(.19,.67,.14));
    float mask=max(high,smoothstep(.57,.724,luma)*smoothstep(-.04,.07,d.y));
    float haze=pow(1.-clamp(d.y+.10,0.,1.),3.);
    vec2 cloud=vec2(fract(longitude+.756+Clock*.00024),clamp(.503-elevation*.84,.015,.49));
    vec3 c=texture2D(Clouds,cloud).rgb;
    c=mix(c,vec3(dot(c,vec3(.27,.61,.12))),.15);
    c=mix(c,vec3(.88,.76,.58),haze*.34);
    c=c*vec3(1.11,1.05,1.)+vec3(.21,.126,.055)*pow(facing,5.);
    vec3 rock=mix(hills,vec3(luma),.37)*vec3(.70,.81,.91);
    rock=mix(rock,vec3(.61,.68,.73),.12+.31*haze);
    rock+=vec3(.37,.216,.128)*pow(facing,7.);
    vec3 sky=mix(rock,c,mask);
    // The bright region follows the same world direction as both shadow maps.
    sky+=vec3(1.,.81,.51)*(.24*pow(facing,56.)+.46*pow(facing,450.)+.6*smoothstep(.99990,.99998,facing));
    gl_FragColor=vec4(sky,1.);
}
