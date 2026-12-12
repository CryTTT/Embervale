use macroquad::prelude::*;
use crate::game::*;
use std::f32::consts::{PI,TAU};
pub fn color(hex:u32)->Color{Color::from_hex(hex)}
fn shade(c:Color,f:f32)->Color{Color::new((c.r*f).min(1.),(c.g*f).min(1.),(c.b*f).min(1.),c.a)}
struct Shape{points:Vec<(Vec3,Vec3)>,faces:Vec<u16>}
fn parse(data:&str)->Shape{
 let mut points=vec![];let mut faces=vec![];
 for line in data.lines(){
 let mut bits=line.split_whitespace();
 match bits.next(){
 Some("v")=>{let mut v=bits.map(|n|n.parse::<f32>().unwrap());let (x,y,z)=(v.next().unwrap(),v.next().unwrap(),v.next().unwrap());points.push((vec3(x,z,-y),Vec3::ZERO))}
 Some("f")=>{let idx:Vec<_>=bits.map(|i|i.parse::<u16>().unwrap()-1).collect();
 for k in 1..idx.len()-1{
 let tri=[idx[0],idx[k],idx[k+1]];let [a,b,c]=tri.map(|i|points[i as usize].0);
 let n=(b-a).cross(c-a).normalize_or_zero();
 for j in tri{points[j as usize].1+=n;faces.push(j)}
 }}
 _=>{}
 }}
 for v in &mut points{v.1=v.1.normalize_or_zero()}
 Shape{points,faces}
}
const BALL:usize=0;const CAP:usize=1;const RING:usize=2;const HELM:usize=3;const TUNIC:usize=4;const TOWER:usize=5;const ROOF:usize=6;const HAT:usize=7;const TREE:usize=8;const BLADE:usize=9;const COLUMN:usize=10;const GEM:usize=11;
const GOLD:u32=0xffbf38;const SILVER:u32=0xc5ddfc;const INK:u32=0x201a37;const TAN:u32=0x975536;const SNOW:u32=0xfff1c7;
const I:Quat=Quat::IDENTITY;
const Y:Vec3=Vec3::Y;
pub struct Graphics{parts:Vec<Shape>,batches:Vec<Mesh>,static_world:Vec<Mesh>,sky:Mesh,floor:Mesh}
fn blank()->Mesh{Mesh{vertices:vec![],indices:vec![],texture:None}}
fn quad(m:&mut Mesh,p:[Vec3;4],uv:[Vec2;4],c:Color){
 let start=m.vertices.len() as u16;
 for j in 0..4{m.vertices.push(Vertex::new2(p[j],uv[j],c))}
 for v in [0,1,2,0,2,3]{m.indices.push(start+v)}
}
impl Graphics{
 pub fn new(bg:Texture2D,ground:Texture2D)->Self{
 macro_rules! part{($n:literal)=>{parse(include_str!(concat!("../models/",$n,".obj")))}}
 let parts=vec![part!("orb"),part!("cap"),part!("ring"),part!("helm"),part!("tunic"),part!("tower"),part!("roof"),part!("hat"),part!("pine"),part!("blade"),part!("column"),part!("gem")];
 let mut sky=blank();sky.texture=Some(bg);
 for i in 0..96{
 let a=i as f32/96.;let b=(i+1) as f32/96.;let x=forward(a*TAU)*72.;let z=forward(b*TAU)*72.;
 let u=|v:f32|((v*4.+0.62).rem_euclid(2.)-1.).abs();
 quad(&mut sky,[x-Y*51.,z-Y*51.,z+Y*53.,x+Y*53.],[vec2(u(a),0.84),vec2(u(b),0.84),vec2(u(b),0.),vec2(u(a),0.)],WHITE);
 quad(&mut sky,[x+Y*53.,z+Y*53.,z+Y*100.,x+Y*100.],[vec2(u(a),0.),vec2(u(b),0.),vec2(u(b),0.001),vec2(u(a),0.001)],WHITE);
 for v in sky.vertices.iter_mut().rev().take(2){v.color[3]=0}
 }
 let mut floor=blank();floor.texture=Some(ground);
 quad(&mut floor,[vec3(-13.,0.,-13.),vec3(13.,0.,-13.),vec3(13.,0.,13.),vec3(-13.,0.,13.)],[Vec2::ZERO,Vec2::X,Vec2::ONE,Vec2::Y],WHITE);
 let mut s=Self{parts,batches:vec![],static_world:vec![],sky,floor};
 s.terrain();s.static_world=std::mem::take(&mut s.batches);s
 }
 fn add(&mut self,kind:usize,at:Vec3,size:Vec3,r:Quat,tone:u32){
 let model=&self.parts[kind];
 if self.batches.last().map_or(true,|m|m.indices.len()+model.faces.len()>4600){self.batches.push(blank())}
 let m=self.batches.last_mut().unwrap();let offset=m.vertices.len() as u16;
 let sun=vec3(-0.47,0.82,-0.33);let tint=color(tone);
 for (pos,n) in &model.points{
 let normal=r*(*n/size).normalize_or_zero();
 let lum=0.75+0.37*normal.dot(sun).max(-0.58)+0.12*normal.y;
 let mut c=shade(tint,lum);
 if tone==SILVER||tone==GOLD{let a=(normal.dot(vec3(-0.62,0.74,0.24)).max(0.)).powi(10);c.r+=0.33*a;c.g+=0.36*a;c.b+=0.42*a}
 m.vertices.push(Vertex::new2(at+r*(*pos*size),Vec2::ZERO,c))
 }
 m.indices.extend(model.faces.iter().map(|i|i+offset))
 }
 fn ball(&mut self,o:Vec3,sz:Vec3,c:u32){self.add(BALL,o,sz,I,c)}
 fn rod(&mut self,a:Vec3,b:Vec3,r:f32,c:u32){
 let d=b-a;if d.length()<0.0001{return}
 self.add(CAP,(a+b)*0.5,vec3(r,d.length(),r),Quat::from_rotation_arc(Y,d.normalize()),c)
 }
 fn terrain(&mut self){
 for side in 0..4{
 let angle=side as f32*PI*0.5;let dir=forward(angle);let right=forward(angle+PI*0.5);
 for k in -5i32..=5{
 let a=dir*10.75+right*(k as f32*2.);
 let h=if k%2==0{1.4}else{0.9};
 self.add(COLUMN,a,vec3(0.39,h,0.39),I,0xe1c998);
 self.ball(a+Y*h,Vec3::splat(0.185),GOLD);
 for j in 0..3{
 let o=a+dir*0.65+right*(j as f32*0.67-0.67);
 self.ball(o+Y*0.26,vec3(0.7,0.48,0.6),[0x539532,0x327744,0x97ba36][j]);
 }
 if k%3==1||k%3== -1{
 let o=a+dir*3.7;
 let ht=3.5+(k as f32*5.45+angle).cos()*1.45;
 self.rod(o,o+Y*ht,0.31,0x734028);
 for j in 0..6{let u=j as f32*1.79;
 self.ball(o+forward(u)*1.13+Y*(ht+u.cos()+0.5),vec3(1.76,1.47,1.76),[0x1f7646,0x74b532,0x4f9c39,0x97c937,0x347539,0x599a29][j])}
 }
 if k%2==0{
 let p=a+dir*8.;self.add(TREE,p,vec3(2.,6.2+2.*(k as f32).cos(),2.),I,0x24705a);
 }
 if k.abs()==3{
 let p=a+dir*2.35;
 self.add(TOWER,p,vec3(1.34,5.,1.34),I,0xf2d3a3);
 self.add(ROOF,p+Y*4.9,vec3(1.58,3.4,1.58),I,0x236bcb);
 self.ball(p+Y*8.35,Vec3::splat(0.22),GOLD);
 self.rod(p+Y*8.35,p+Y*9.6,0.04,GOLD);
 for j in 0..12{let d=forward(j as f32*PI/6.);
 self.ball(p+Y*3.36+d*1.058,vec3(0.14,0.42,0.14),0x354263)}
 }
 }
 }
 }
 fn weapon(&mut self,at:Vec3,rot:Quat,which:u8,pull:f32,scale:f32){
 let pt=|x,y,z|at+rot*vec3(x,y,z)*scale;
 if which==1{
 self.rod(pt(0.,-0.18,0.),pt(0.,0.17,0.),0.035*scale,TAN);
 self.add(BLADE,pt(0.,0.14,0.),vec3(0.095,1.05,0.13)*scale,rot,SILVER);
 self.rod(pt(-0.21,0.14,0.),pt(0.21,0.14,0.),0.035*scale,GOLD);
 for k in [-1.,1.]{self.ball(pt(k*0.2,0.145,0.),Vec3::splat(0.048*scale),GOLD)}
 self.ball(pt(0.,0.14,0.),Vec3::splat(0.085*scale),GOLD);
 self.ball(pt(0.,0.14,0.064),Vec3::splat(0.048*scale),0x0e9df4);
 self.ball(pt(0.,-0.16,0.),Vec3::splat(0.061*scale),GOLD)
 }else if which==2{
 for side in [-1.,1.]{
 let mut prev=at;
 for j in 1..=10{let a=j as f32*0.1;let next=pt(0.,a*0.63*side,0.27*a*a+0.055*pull*a);
 self.rod(prev,next,(0.041-0.019*a)*scale,if j==2||j>8{GOLD}else{TAN});prev=next}
 self.rod(prev,pt(0.,0.,0.27+pull*0.44),0.006*scale,SNOW);
 }
 if pull>0.{self.rod(pt(0.,0.,-0.48+pull*0.4),pt(0.,0.,0.27+pull*0.44),0.015*scale,TAN)}
 }
 }
 fn hero(&mut self,p:&Hero,t:f32,own:bool){
 let r=Quat::from_rotation_y(-p.yaw);
 let speed=(p.vel.xz().length()/4.).min(1.);let gait=p.gait;
 let rise=0.027*speed*(gait*2.).cos()+0.011*(t*3.5).sin()-p.low;
 let o=|x,y,z|p.pos+r*vec3(x,y+rise,z);
 let skin=p.skin.min(3);
 let cloth=if p.flash>0.33{0xfa493a}else{[0x2051bc,0x08744f,0x792dcc,0xc12e38][skin]};
 let body=[SILVER,0x3b9862,0x924ace,0xf18827][skin];
 let swing=(PI*(p.attack/0.22)).sin();
 let mut hand=Vec3::ZERO;
 for side in [-1.,1.]{
 let step=(gait.sin()*side)*speed;
 let foot=p.pos+r*vec3(0.135*side,0.105+step.max(0.)*0.145,0.22*step);
 let hip=o(0.13*side,0.62,0.);let knee=(foot+hip)*0.5+r*vec3(0.,0.,-0.09-0.073*step.abs());
 self.rod(hip,knee,0.11,INK);self.rod(knee,foot,0.109,TAN);
 self.ball(knee,vec3(0.113,0.119,0.116),body);
 self.add(BALL,foot+r*vec3(0.,0.,-0.065),vec3(0.134,0.118,0.209),r,0x5c342b);
 let shoulder=o(side*0.304,1.105,0.);
 let wrist=if side>0.&&p.weapon()!=0{o(0.405-swing*0.33,0.87+swing*0.33,-0.32-swing*0.46-p.charge*0.2)}
 else{o(side*0.38,0.717,0.15*step-0.14)};
 let elbow=(shoulder+wrist)*0.5+r*vec3(side*0.07,-0.04,0.085);
 self.rod(shoulder,elbow,0.10,cloth);self.rod(elbow,wrist,0.09,body);
 self.ball(shoulder,vec3(0.156,0.138,0.174),body);
 self.ball(wrist,Vec3::splat(0.117),TAN);
 if side>0.{hand=wrist}
 }
 self.add(TUNIC,o(0.,0.51,0.),vec3(0.325,0.73,0.237),r,cloth);
 self.add(CAP,o(0.,0.805,0.),vec3(0.266,0.115,0.218),r,TAN);
 self.ball(o(0.,0.804,-0.217),Vec3::splat(0.079),GOLD);
 self.add(BALL,o(0.,0.824,0.238),vec3(0.31,0.51,0.073),r*Quat::from_rotation_x(-0.22-speed*0.3),cloth);
 self.add(GEM,o(0.,0.79,0.328),vec3(0.106,0.254,0.062),r,GOLD);
 self.add(RING,o(0.,1.224,0.),vec3(0.286,0.79,0.244),r,cloth);
 self.ball(o(0.,1.18,-0.256),Vec3::splat(0.069),GOLD);
 let hr=r*Quat::from_rotation_x(p.pitch*0.63);
 let head=|x,y,z|o(0.,1.54,0.)+hr*vec3(x,y,z);
 self.add(HELM,head(0.,-0.258,0.),vec3(0.346,0.598,0.334),hr,body);
 self.add(BALL,head(0.,-0.042,-0.208),vec3(0.293,0.206,0.174),hr,[0x12142a,0xb76843,0x16102d,0xffe2bb][skin]);
 for k in [-1.,1.]{
 self.add(BALL,head(k*0.105,-0.04,-0.373),vec3(0.031,0.074,0.015),hr,[0x43eaff,0xffdb61,0x65ffdc,INK][skin]);
 if skin==3||skin==1{self.add(GEM,head(0.22*k,0.12,0.),vec3(0.119,0.41,0.128),hr*Quat::from_rotation_z(-k*0.4),if skin==3{body}else{0xf5a767})}
 }
 if skin==2{self.add(HAT,head(0.,0.085,0.),vec3(0.54,0.57,0.54),hr*Quat::from_rotation_z(-0.12),cloth);
 self.add(GEM,head(0.,0.1,-0.33),vec3(0.081,0.177,0.076),hr,0x47eaff)}
 if skin==0||skin==1{
 self.add(RING,head(0.,0.11,0.),vec3(0.351,0.39,0.359),hr,GOLD);
 for j in 0..5{let u=j as f32*0.1;self.add(BALL,head(0.,0.375+u*(0.57-1.8*u),u),vec3(0.071,0.123,0.137),hr,if skin==0{0xf32641}else{0xf89e31})}
 }
 if skin==3{self.ball(head(0.,-0.092,-0.384),Vec3::splat(0.045),INK);
 for j in 0..6{let u=j as f32*0.12;self.ball(o(0.17*(t*3.+u).cos(),0.56+u*u,0.25+u),Vec3::splat(0.137),if j>3{SNOW}else{body})}}
 let tilt=if p.blocking{1.1}else{0.17+swing*1.25};
 self.weapon(hand,r*Quat::from_rotation_z(if p.blocking{0.9}else{-0.15})*Quat::from_rotation_x(-tilt),p.weapon(),p.charge,0.87);
 if !own&&p.flash>0.29{for k in 0..10{let f=k as f32;let d=(0.5-p.flash)*4.;self.ball(o(f.sin()*d,1.2+f.cos()*d,(f*2.).cos()*d),Vec3::splat(0.04),if p.crit{GOLD}else{SNOW})}}
 }

 pub fn render(&mut self,w:&World,me:&Hero,view:u8,time:f32,extra:f32)->Camera3D{
 let f=look(me.yaw,me.pitch);let right=forward(me.yaw+PI*0.5);let up=right.cross(f);
 let sway=me.gait.sin()*(me.vel.xz().length()/5.).min(1.);
 let eye=me.eye()+Y*(sway*0.013);
 let mut cam=Camera3D{position:eye,target:eye+f,up:Y,fovy:(68.+extra).to_radians(),z_far:150.,z_near:0.025,..Default::default()};
 if view!=0{
 let back=if view==1{-1.}else{1.};
 let mut arm=f*back*4.75+Y*0.94+right*0.78;
 for j in [0,2]{if (eye[j]+arm[j]).abs()>10.05{arm*=((10.05*arm[j].signum()-eye[j])/arm[j]).clamp(0.15,1.)}}
 cam.position=eye+arm;cam.position.y=cam.position.y.max(0.32);
 cam.target=if view==1{eye+f*if me.weapon()==2{9.}else{3.}}else{eye-Y*0.38};
 }
 set_camera(&cam);draw_mesh(&self.sky);draw_mesh(&self.floor);
 for m in &self.static_world{draw_mesh(m)}
 for k in 0..4{
 let dir=forward(k as f32*1.570796);
 let o=dir*10.8;
 for (h,w,c) in [(0.33,0.68,0xc3a584),(0.695,0.1,0xffdfae)]{
 draw_cube(o+Y*h,if k%2==0{vec3(21.6,w,0.47)}else{vec3(0.47,w,21.6)},None,color(c))
 }
 }
 self.batches.clear();
 for p in &w.p{
 if p.id!=me.id&&if me.enemy==0{p.enemy!=0}else{p.id!=me.enemy}{continue}
 let shadow=vec3(p.pos.x,0.012,p.pos.z);
 self.add(BALL,shadow,vec3(0.48,0.008,0.35),I,0x8f6747);
 if p.id!=me.id||(view!=0&&cam.position.distance(eye)>1.05){self.hero(p,time,p.id==me.id)}
 if let Some((o,_,item,_))=p.drop{self.weapon(o+Y*(0.25+0.07*(time*3.).sin()),Quat::from_rotation_y(time),item,0.,0.55)}
 }
 for b in &w.arrows{if b.owner==me.id||b.target==me.id{
 let d=b.v.normalize_or_zero();self.rod(b.pos,b.pos-d*0.66,0.022,TAN);self.ball(b.pos,Vec3::splat(0.052),SILVER);
 self.ball(b.pos-d*0.62,Vec3::splat(0.055),SNOW)
 }}
 if view==0&&me.enemy!=0{
 let swing=(me.attack/0.22*PI).sin();let tilt=if me.blocking{1.12}else{0.21+swing*1.23};
 let anchor=eye+right*(0.445-swing*0.34)+f*(0.61+me.charge*0.18)-up*(0.293-0.08*swing+0.012*sway);
 let turn=Quat::from_rotation_y(-me.yaw)*Quat::from_rotation_x(me.pitch);
 let r=turn*Quat::from_rotation_z(if me.blocking{1.05}else{0.25})*Quat::from_rotation_x(-tilt);
 self.weapon(anchor,r,me.weapon(),me.charge,0.54);
 self.rod(eye+right*0.26-up*0.36+f*0.14,anchor,0.086,SILVER);self.ball(anchor,Vec3::splat(0.081),TAN);
 }
 for m in &self.batches{draw_mesh(m)}
 set_default_camera();cam
 }
}
