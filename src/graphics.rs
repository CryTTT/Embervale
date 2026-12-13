mod sky;
mod toon;
mod characters;
use macroquad::prelude::*;
use crate::game::*;
use std::collections::HashMap;
use std::f32::consts::{PI,TAU};
pub fn color(hex:u32)->Color{Color::from_hex(hex)}
struct Shape{points:Vec<(Vec3,Vec3)>,faces:Vec<u16>}
fn parse(data:&str)->Shape{
 let mut points=Vec::with_capacity(128);let mut faces=Vec::with_capacity(384);
 for line in data.lines(){
 let mut bits=line.split_whitespace();
 match bits.next(){
 Some("v")=>{let mut v=bits.map(|n|n.parse::<f32>().unwrap());let (x,y,z)=(v.next().unwrap(),v.next().unwrap(),v.next().unwrap());points.push((vec3(x,z,-y),Vec3::ZERO))}
 Some("f")=>{
  let mut idx=[0u16;8];let mut len=0usize;
  for tok in bits{if len<8{idx[len]=tok.parse::<u16>().unwrap()-1;len+=1}}
  for k in 1..len.saturating_sub(1){
   let tri=[idx[0],idx[k],idx[k+1]];let [a,b,c]=tri.map(|i|points[i as usize].0);
   let n=(b-a).cross(c-a).normalize_or_zero();
   for j in tri{points[j as usize].1+=n;faces.push(j)}
  }
 }
 _=>{}
 }}
 for v in &mut points{v.1=v.1.normalize_or_zero()}
 Shape{points,faces}
}
const BALL:usize=0;
const CAP:usize=1;
const RING:usize=2;
const TOWER:usize=3;
const ROOF:usize=4;
const HAT:usize=5;
const TREE:usize=6;
const BLADE:usize=7;
const COLUMN:usize=8;
const GEM:usize=9;
const PAULDRON:usize=10;
const EAR:usize=11;
const QUIVER:usize=12;
const ROCK:usize=13;
const LANTERN:usize=14;
const ORB_LOD:usize=15;
const ORB_TINY:usize=16;
const FOLIAGE:usize=17;
const BALUSTER:usize=18;
const ARCH:usize=19;
const IVY:usize=20;
const GOLD:u32=0xffbf38;const SILVER:u32=0xc5ddfc;const INK:u32=0x201a37;const TAN:u32=0x975536;const SNOW:u32=0xfff1c7;
const I:Quat=Quat::IDENTITY;
const Y:Vec3=Vec3::Y;
const MAX_BATCH_VERTS:usize=9800;
const MAX_BATCH_INDICES:usize=4960;
// Pre-normalized directional sun & specular half-vector
const SUN_DIR:Vec3=Vec3::new(-0.46976,0.81959,-0.32983);
const SPEC_DIR:Vec3=Vec3::new(-0.62344,0.74411,0.24133);
const TOWERS:[ (f32,f32,f32,f32,u32); 8 ]=[
   (-6.2,13.6,1.55,6.4,0x236bcb),
   ( 6.2,13.6,1.32,4.8,0x2b75d4),
   (-6.2,-13.6,1.38,5.1,0x236bcb),
   ( 6.2,-13.6,1.60,6.8,0x1f5eb5),
   (13.6,-6.2,1.45,5.6,0x236bcb),
   (13.6, 6.2,1.28,4.6,0x2b75d4),
   (-13.6,-6.2,1.34,5.0,0x236bcb),
   (-13.6, 6.2,1.52,6.1,0x1f5eb5),
  ];
const SHADOW_RING:[(f32,f32);12]=[
 (1.0,0.0),(0.8660254,0.5),(0.5,0.8660254),(0.0,1.0),
 (-0.5,0.8660254),(-0.8660254,0.5),(-1.0,0.0),(-0.8660254,-0.5),
 (-0.5,-0.8660254),(0.0,-1.0),(0.5,-0.8660254),(0.8660254,-0.5),
];
#[derive(Clone,Copy,Default)]
struct AnimState{
 prev_pos:Vec3,
 prev_yaw:f32,
 yaw_vel:f32,
 smooth_vel:Vec2,
 land_squash:f32,
 land_vel:f32,
 land_cooldown:f32,
 air_vy_min:f32,
 was_grounded:bool,
 stride_phase:f32,
 cape_lag:Vec2,
 air_blend:f32,
 init:bool,
}
impl AnimState{
 fn step(&mut self,p:&Hero,dt:f32)->bool{
  if !self.init||p.pos.distance_squared(self.prev_pos)>4.{
   self.prev_pos=p.pos;self.prev_yaw=p.yaw;
   self.smooth_vel=Vec2::ZERO;
   self.was_grounded=p.pos.y<=0.02;
   self.air_vy_min=0.;self.land_cooldown=0.;
   self.stride_phase=p.gait;self.init=true;return false;
  }
  let dyaw=(p.yaw-self.prev_yaw).sin().atan2((p.yaw-self.prev_yaw).cos());
  let raw_yaw_vel=(dyaw/dt).clamp(-10.,10.);
  self.yaw_vel+=(raw_yaw_vel-self.yaw_vel)*(1.-(-12.*dt).exp());

  self.land_cooldown=(self.land_cooldown-dt).max(0.);
  let grounded=p.pos.y<=0.02;
  if !grounded{
   let est_vy=((p.pos.y-self.prev_pos.y)/dt).min(p.vel.y);
   self.air_vy_min=self.air_vy_min.min(est_vy);
  }
  let mut landed=false;
  if grounded&&!self.was_grounded&&self.air_vy_min< -1.2&&self.land_cooldown<=0.{
   let impact=(-self.air_vy_min).clamp(1.5,14.)*0.042;
   self.land_vel+=impact*14.;
   self.land_cooldown=0.14;
   landed=true;
  }
  if grounded{self.air_vy_min=0.;}
  self.was_grounded=grounded;

  let acc=-150.*self.land_squash-19.*self.land_vel;
  self.land_vel+=acc*dt;
  self.land_squash=(self.land_squash+self.land_vel*dt).clamp(-0.04,0.22);

  let target_air=if grounded{0.}else{1.};
  self.air_blend+=(target_air-self.air_blend)*(1.-(-14.*dt).exp());

  // Drive locomotion from actual rendered displacement so wall/obstacle blocking stops feet cleanly
  let disp_vel=(p.pos-self.prev_pos).xz()/dt;
  self.smooth_vel+=(disp_vel-self.smooth_vel)*(1.-(-22.*dt).exp());
  if self.smooth_vel.length_squared()<0.002&&disp_vel.length_squared()<0.002{
   self.smooth_vel=Vec2::ZERO;
  }
  let horiz_speed=self.smooth_vel.length();
  let ground_factor=1.-self.air_blend*0.85;
  if horiz_speed>0.06{
   self.stride_phase=(self.stride_phase+horiz_speed*4.425*dt*ground_factor).rem_euclid(TAU);
  }else{
   let nearest=if self.stride_phase<PI{0.}else{TAU};
   self.stride_phase+=(nearest-self.stride_phase)*(1.-(-8.*dt).exp());
  }

  let r=Quat::from_rotation_y(-p.yaw);
  let local_v=(r.inverse()*vec3(self.smooth_vel.x,0.,self.smooth_vel.y)).xz();
  let target_lag=vec2(local_v.x*0.045+self.yaw_vel*0.025,local_v.y*0.055);
  self.cape_lag+=(target_lag-self.cape_lag)*(1.-(-9.*dt).exp());

  self.prev_pos=p.pos;self.prev_yaw=p.yaw;
  landed
 }
}
#[derive(Clone,Copy,Default)]
struct Puff{pos:Vec3,vel:Vec3,age:f32,life:f32,sz:f32}
struct StaticBatch{mesh:Mesh,center:Vec3,radius:f32}
pub struct Graphics{
 parts:Vec<Shape>,
 batches:Vec<Mesh>,
 active_batches:usize,
 static_world:Vec<StaticBatch>,
 sky:sky::Sky,
 toon:toon::Toon,
 floor:Mesh,
 anims:HashMap<u32,AnimState>,
 puffs:[Puff;24],
 puff_idx:usize,
 last_time:f32,
 building:bool,
 bench_on:bool,
 bench_ring:[f32;60],
 bench_len:usize,
}
#[inline]
fn vtx(position:Vec3,uv:Vec2,c:Color,n:Vec3,rim:f32)->Vertex{
 Vertex{position,uv,color:c.into(),normal:vec4(n.x,n.y,n.z,rim)}
}
fn blank()->Mesh{Mesh{vertices:Vec::with_capacity(2048),indices:Vec::with_capacity(4960),texture:None}}
fn quad(m:&mut Mesh,p:[Vec3;4],uv:[Vec2;4],c:Color){
 let start=m.vertices.len() as u16;
 for j in 0..4{m.vertices.push(Vertex::new2(p[j],uv[j],c))}
 for v in [0,1,2,0,2,3]{m.indices.push(start+v)}
}
impl Graphics{
 pub fn new(ground:Texture2D)->Self{
 macro_rules! part{($n:literal)=>{parse(include_str!(concat!("../models/",$n,".obj")))}}
 let parts=vec![part!("orb"),part!("cap"),part!("ring"),part!("tower"),part!("roof"),part!("hat"),part!("pine"),part!("blade"),part!("column"),part!("gem"),part!("pauldron"),part!("ear"),part!("quiver"),part!("rock"),part!("lantern"),part!("orb_lod"),part!("orb_tiny"),part!("foliage"),part!("baluster"),part!("arch"),part!("ivy")];
 let sky=sky::Sky::new();
 let toon=toon::Toon::new();
 let mut floor=blank();floor.texture=Some(ground);
 // Bake the cool cast shadows from the walls and spires into the courtyard mesh.
 const GRID:u16=28;
 for j in 0..=GRID {
     for i in 0..=GRID {
         let uv=vec2(i as f32,j as f32)/GRID as f32;
         let xz=uv*26.-13.;
         let mut shade=((xz.abs().max_element()-8.9)*0.6).clamp(0.,1.)*0.62;
         let light=vec2(0.55,1.);
         for &(x,z,r,h,_) in &TOWERS {
             let offset=xz-vec2(x,z);
             let height=(offset.dot(light)/light.length_squared()).clamp(0.,1.68*h);
             let width=r*(1.-((height/h-1.)*1.45).clamp(0.,0.99));
             shade=shade.max(((width+0.65-(offset-light*height).length())/1.05).clamp(0.,1.));
         }
         let tint=Color::new(0.97-0.38*shade,0.955-0.27*shade,0.99-0.12*shade,1.);
         floor.vertices.push(Vertex::new2(vec3(xz.x,0.,xz.y),uv,tint));
         if i<GRID && j<GRID {
             let k=j*(GRID+1)+i;
             let l=k+GRID+1;
             floor.indices.extend_from_slice(&[k,k+1,l+1,k,l+1,l]);
         }
     }
 }
 let bench_on=std::env::var_os("EMBER_BENCH").is_some();
 let mut s=Self{parts,batches:vec![blank()],active_batches:1,static_world:vec![],sky,toon,floor,anims:HashMap::new(),puffs:[Puff::default();24],puff_idx:0,last_time:0.,building:true,bench_on,bench_ring:[0.;60],bench_len:0};
 s.terrain();s.flush_static();s.building=false;s.begin_batches();s
 }
 fn begin_batches(&mut self){
  if self.batches.is_empty(){self.batches.push(blank())}
  self.active_batches=1;
  self.batches[0].vertices.clear();
  self.batches[0].indices.clear();
 }
 fn ensure_batch(&mut self,add_verts:usize,add_idx:usize)->usize{
  let cur=&self.batches[self.active_batches-1];
  if cur.vertices.len()+add_verts>MAX_BATCH_VERTS||cur.indices.len()+add_idx>MAX_BATCH_INDICES{
   if self.active_batches>=self.batches.len(){self.batches.push(blank())}
   let m=&mut self.batches[self.active_batches];
   m.vertices.clear();m.indices.clear();
   self.active_batches+=1;
  }
  self.active_batches-1
 }
 fn flush_static(&mut self){
  for m in self.batches[..self.active_batches].iter_mut(){
   if m.indices.is_empty(){continue}
   let mut bmin=Vec3::splat(f32::MAX);
   let mut bmax=Vec3::splat(f32::MIN);
   for v in &m.vertices{
    let p=vec3(v.position.x,v.position.y,v.position.z);
    bmin=bmin.min(p);bmax=bmax.max(p);
   }
   let center=(bmin+bmax)*0.5;
   let radius=(bmax-center).length();
   let mesh=std::mem::replace(m,blank());
   self.static_world.push(StaticBatch{mesh,center,radius});
  }
  self.begin_batches();
 }
 #[inline]
 fn lit_color(world_pos:Vec3,normal:Vec3,tint:Color,tone:u32,haze_on:bool)->Color{
  let ndl=normal.dot(SUN_DIR);
  let band=((ndl+0.11)/0.23).clamp(0.,1.);
  let sun_lit=0.56*band*band*(3.-2.*band)+0.44*ndl.max(0.);
  let hemi=0.5+0.5*normal.y;
  let bounce=(-normal.y).max(0.)*0.12;
  let mut c=Color::new(
   (tint.r*(0.52+0.55*sun_lit+0.11*hemi+bounce)).min(1.),
   (tint.g*(0.56+0.49*sun_lit+0.12*hemi+bounce*0.9)).min(1.),
   (tint.b*(0.69+0.29*sun_lit+0.15*hemi+bounce*0.7)).min(1.),
   tint.a
  );
  if tone==SILVER||tone==GOLD{
   let a=(normal.dot(SPEC_DIR).max(0.)).powi(10);
   c.r=(c.r+0.33*a).min(1.);c.g=(c.g+0.36*a).min(1.);c.b=(c.b+0.42*a).min(1.);
  }else if tone==0x43eaff||tone==0x47eaff||tone==0x65ffdc||tone==0xffc857{
   c.r=(c.r.max(tint.r*0.92)).min(1.);c.g=(c.g.max(tint.g*0.92)).min(1.);c.b=(c.b.max(tint.b*0.92)).min(1.);
  }
  if haze_on{
   let dist_sq=world_pos.x*world_pos.x+world_pos.z*world_pos.z;
   if dist_sq>225.{
    let dist=dist_sq.sqrt();
    let haze=((dist-11.)/53.).clamp(0.,0.68);
    let sky_haze=color(0xb4d9ec);
    c.r+=(sky_haze.r-c.r)*haze;
    c.g+=(sky_haze.g-c.g)*haze;
    c.b+=(sky_haze.b-c.b)*haze;
   }
  }
  c
 }
 fn add(&mut self,kind:usize,at:Vec3,size:Vec3,r:Quat,tone:u32){
  let haze_on=self.building;
  let tint=color(tone);
  let inv_size=Vec3::ONE/size;
  let (pts_len,faces_len)={let m=&self.parts[kind];(m.points.len(),m.faces.len())};
  let bi=self.ensure_batch(pts_len,faces_len);
  let m=&mut self.batches[bi];
  let model=&self.parts[kind];
  let offset=m.vertices.len() as u16;
  let rim=if haze_on{0.14}else{0.28};
  for (pos,n) in &model.points{
   let normal=(r*(*n*inv_size)).normalize_or_zero();
   let wpos=at+r*(*pos*size);
   let c=Self::lit_color(wpos,normal,tint,tone,haze_on);
   m.vertices.push(vtx(wpos,Vec2::ZERO,c,normal,rim))
  }
  m.indices.extend(model.faces.iter().map(|i|i+offset))
 }
 fn block_box(&mut self,at:Vec3,size:Vec3,tone:u32){
  let haze_on=self.building;
  let bi=self.ensure_batch(24,36);
  let m=&mut self.batches[bi];
  let tint=color(tone);
  let h=size*0.5;
  let faces:[([Vec3;4],Vec3);6]=[
   ([vec3(-h.x,h.y,-h.z),vec3(h.x,h.y,-h.z),vec3(h.x,h.y,h.z),vec3(-h.x,h.y,h.z)],Y),
   ([vec3(-h.x,-h.y,h.z),vec3(h.x,-h.y,h.z),vec3(h.x,-h.y,-h.z),vec3(-h.x,-h.y,-h.z)],-Y),
   ([vec3(-h.x,-h.y,h.z),vec3(h.x,-h.y,h.z),vec3(h.x,h.y,h.z),vec3(-h.x,h.y,h.z)],Vec3::Z),
   ([vec3(h.x,-h.y,-h.z),vec3(-h.x,-h.y,-h.z),vec3(-h.x,h.y,-h.z),vec3(h.x,h.y,-h.z)],-Vec3::Z),
   ([vec3(h.x,-h.y,h.z),vec3(h.x,-h.y,-h.z),vec3(h.x,h.y,-h.z),vec3(h.x,h.y,h.z)],Vec3::X),
   ([vec3(-h.x,-h.y,-h.z),vec3(-h.x,-h.y,h.z),vec3(-h.x,h.y,h.z),vec3(-h.x,h.y,-h.z)],-Vec3::X),
  ];
  for (pts,n) in faces{
   let p=pts.map(|v|at+v);
   let c=Self::lit_color(at,n,tint,tone,haze_on);
   let start=m.vertices.len() as u16;
   for j in 0..4{m.vertices.push(vtx(p[j],Vec2::ZERO,c,n,0.12))}
   for v in [0,1,2,0,2,3]{m.indices.push(start+v)}
  }
 }
 fn soft_shadow(&mut self,pos:Vec3,rx:f32,rz:f32,alpha:f32){
  let bi=self.ensure_batch(13,36);
  let m=&mut self.batches[bi];
  let center=m.vertices.len() as u16;
  m.vertices.push(Vertex::new2(pos,Vec2::ZERO,Color::new(0.18,0.11,0.08,alpha)));
  for (cx,sz) in SHADOW_RING{
   m.vertices.push(Vertex::new2(pos+vec3(cx*rx,0.,sz*rz),Vec2::ZERO,Color::new(0.18,0.11,0.08,0.)));
  }
  for i in 0..12u16{
   let next=(i+1)%12;
   m.indices.extend_from_slice(&[center,center+1+i,center+1+next]);
  }
 }
 fn ball(&mut self,o:Vec3,sz:Vec3,c:u32){self.add(BALL,o,sz,I,c)}
 fn ball_lod(&mut self,o:Vec3,sz:Vec3,c:u32){self.add(ORB_LOD,o,sz,I,c)}
 fn ball_tiny(&mut self,o:Vec3,sz:Vec3,c:u32){self.add(ORB_TINY,o,sz,I,c)}
 fn flower(&mut self,pos:Vec3,sway:f32,tone:u32){
  let bi=self.ensure_batch(6,12);
  let m=&mut self.batches[bi];
  let off=m.vertices.len() as u16;
  let c=Self::lit_color(pos,Y,color(tone),tone,false);
  let tip=pos+vec3(sway*0.16,0.22,sway*0.08);
  for p in [pos-vec3(0.08,0.,0.),pos+vec3(0.08,0.,0.),pos-vec3(0.,0.,0.08),pos+vec3(0.,0.,0.08),tip,pos+Y*0.05]{
   m.vertices.push(Vertex::new2(p,Vec2::ZERO,c));
  }
  for tri in [[off,off+1,off+4],[off+1,off,off+4],[off+2,off+3,off+4],[off+3,off+2,off+4]]{
   m.indices.extend_from_slice(&tri);
  }
 }
  fn spawn_puff(&mut self,pos:Vec3,vel:Vec3,sz:f32,life:f32){
   self.puffs[self.puff_idx]=Puff{pos,vel,age:0.,life,sz};
   self.puff_idx=(self.puff_idx+1)%24;
  }
  fn slash_arc(&mut self,center:Vec3,rot:Quat,prog:f32,col:u32){
   let bi=self.ensure_batch(14,30);
   let m=&mut self.batches[bi];
   let off=m.vertices.len() as u16;
   let tint=color(col);
   let alpha=(prog*PI).sin()*0.62;
   let sweep_start=-0.95+prog*1.35;
   for s in 0..7{
    let u=s as f32/6.;
    let a=sweep_start-u*1.15;
    let dir=rot*vec3(a.sin(),0.15-u*0.25,-a.cos());
    let edge_fade=(u*PI).sin();
    let c=Color::new(tint.r,tint.g,tint.b,alpha*edge_fade);
    let r_in=0.58+0.08*u;
    let r_out=1.08+0.12*edge_fade;
    m.vertices.push(vtx(center+dir*r_in,Vec2::ZERO,c,Y,0.3));
    m.vertices.push(vtx(center+dir*r_out,Vec2::ZERO,Color::new(1.,0.98,0.9,alpha*edge_fade),Y,0.3));
   }
   for s in 0..6u16{
    let i0=off+s*2;
    m.indices.extend_from_slice(&[i0,i0+1,i0+3,i0,i0+3,i0+2]);
   }
  }
  fn grass_tuft(&mut self,pos:Vec3,ang:f32,h:f32){
  let bi=self.ensure_batch(6,6);
  let m=&mut self.batches[bi];
  let off=m.vertices.len() as u16;
  let base_c=Self::lit_color(pos,Y,color(0x2f7d3a),0x2f7d3a,true);
  let tip_c=Self::lit_color(pos+Y*h,Y,color(0xa2d64b),0xa2d64b,true);
  let d0=vec3(ang.cos(),0.,ang.sin())*0.14;
  let d1=vec3(-ang.sin(),0.,ang.cos())*0.14;
  m.vertices.push(vtx(pos-d0,vec2(-1.,0.),base_c,Y,0.1));
  m.vertices.push(vtx(pos+d0,vec2(-1.,0.),base_c,Y,0.1));
  m.vertices.push(vtx(pos+Y*h+d0*0.2,vec2(-1.,1.),tip_c,Y,0.28));
  m.vertices.push(vtx(pos-d1,vec2(-1.,0.),base_c,Y,0.1));
  m.vertices.push(vtx(pos+d1,vec2(-1.,0.),base_c,Y,0.1));
  m.vertices.push(vtx(pos+Y*h*0.88+d1*0.25,vec2(-1.,0.9),tip_c,Y,0.28));
  m.indices.extend_from_slice(&[off,off+1,off+2,off+3,off+4,off+5]);
 }
 fn rod(&mut self,a:Vec3,b:Vec3,r:f32,c:u32){
 let d=b-a;if d.length()<0.0001{return}
 self.add(CAP,(a+b)*0.5,vec3(r,d.length(),r),Quat::from_rotation_arc(Y,d.normalize()),c)
 }
 fn cape(&mut self,rows:[(Vec3,Quat,f32);5],tone:u32){
  let bi=self.ensure_batch(15,24);
  let m=&mut self.batches[bi];
  let offset=m.vertices.len() as u16;
  let tint=color(tone);
  for i in 0..5{
   let (pos,rot,w)=rows[i];
   let prev=rows[i.saturating_sub(1)].0;
   let next=rows[(i+1).min(4)].0;
   let down=(next-prev).normalize_or_zero();
   let right=rot*Vec3::X;
   let base_n=right.cross(down).normalize_or_zero();
   let fold=0.032*(i as f32/4.).sqrt();
   for (sx,dz,nx) in [(-w,0.,-0.25),(0.,fold,0.),(w,0.,0.25)]{
    let n=(base_n+right*nx).normalize_or_zero();
    let vpos=pos+rot*vec3(sx,0.,dz);
    let c=Self::lit_color(vpos,n,tint,tone,false);
    m.vertices.push(vtx(vpos,Vec2::ZERO,c,n,0.24));
   }
  }
  for i in 0..4u16{
   let r0=offset+i*3;let r1=r0+3;
   for tri in [[r0,r0+1,r1+1],[r0,r1+1,r1],[r0+1,r0+2,r1+2],[r0+1,r1+2,r1+1]]{
    m.indices.extend_from_slice(&tri);
   }
  }
 }
 fn terrain(&mut self){
  // 1. Open medieval courtyard balustrades, cardinal bridge arches, and stone causeways
  for side in 0..4{
   let angle=side as f32*PI*0.5;
   let dir=forward(angle);
   let right=forward(angle+PI*0.5);
   let wall_at=dir*10.8;
   // Low stone curb + raised coping rail with open center gate gap (k=0) for clear bridge access & moat sightlines
   for span_off in [-6.0f32,6.0]{
    let span_pos=wall_at+right*span_off;
    let curb_sz=if side%2==0{vec3(9.6,0.16,0.46)}else{vec3(0.46,0.16,9.6)};
    let rail_sz=if side%2==0{vec3(9.8,0.10,0.56)}else{vec3(0.56,0.10,9.8)};
    self.block_box(span_pos+Y*0.08,curb_sz,0xc3a584);
    self.block_box(span_pos+Y*0.72,rail_sz,0xffdfae);
   }
   // Turned medieval stone balusters between columns (skipping central gate opening)
   let bal_rot=Quat::from_rotation_y(-angle);
   for k in -9i32..=9{
    if k.abs()<=1{continue}
    let bx=k as f32*1.0+if k>0{0.5}else{-0.5};
    if bx.abs()>9.6{continue}
    self.add(BALUSTER,wall_at+right*bx+Y*0.14,vec3(0.14,0.56,0.14),bal_rot,0xe7d2a7);
   }
   // Outer terrace plinth & stone bridge over moat
   let bridge_sz=if side%2==0{vec3(3.4,0.45,6.2)}else{vec3(6.2,0.45,3.4)};
   self.block_box(dir*14.4-Y*0.24,bridge_sz,0xb89c7d);
   for s in [-1.5,1.5]{
    self.add(COLUMN,dir*12.5+right*s-Y*0.1,vec3(0.32,1.15,0.32),I,0xd8be91);
    self.ball_lod(dir*12.5+right*s+Y*1.08,Vec3::splat(0.16),GOLD);
   }
   // Sculpted stone gateway arch at each cardinal courtyard entrance
   let arch_rot=Quat::from_rotation_y(-angle);
   self.add(ARCH,dir*10.75+Y*1.42,vec3(1.62,1.38,0.68),arch_rot,0xe7d2a7);
   self.add(GEM,dir*10.75+Y*2.86,vec3(0.14,0.22,0.14),arch_rot,GOLD);

   for k in -5i32..=5{
    let a=dir*10.75+right*(k as f32*2.);
    let is_corner=k.abs()==5;
    let is_gate=k.abs()==1;
    let h=if is_corner{1.75}else if is_gate{1.68}else if k%2==0{1.28}else{0.92};
    if k!=0{
     self.add(COLUMN,a,vec3(if is_corner{0.46}else{0.38},h,if is_corner{0.46}else{0.38}),I,0xe1c998);
     if is_corner{
      // Corner wrought-iron & gold courtyard lantern
      self.add(LANTERN,a+Y*h,vec3(0.24,0.42,0.24),I,0x354263);
      self.ball_tiny(a+Y*(h+0.26),Vec3::splat(0.12),0xffc857);
     }else{
      self.ball_lod(a+Y*h,Vec3::splat(if is_gate{0.21}else{0.175}),GOLD);
     }
    }
    // Varied courtyard planter hedges outside the wall
    if !is_corner&&k!=0{
     let bush_col=[0x468f35,0x2f7443,0x85b337,0x5ba33a];
     for j in 0..3{
      let o=a+dir*0.66+right*(j as f32*0.66-0.66);
      let b_h=0.42+0.12*((k+j as i32) as f32*1.3).sin().abs();
      self.ball_lod(o+Y*0.24,vec3(0.66,b_h,0.56),bush_col[((k.abs() as usize)+j)%4]);
     }
    }
   }
   self.flush_static();
  }

  // 2. Surrounding turquoise-cerulean moat & rolling emerald valley hills + distant peaks (split into 4 quadrants for culling)
  let segs=64usize;
  let rings:[f32;6]=[12.2,17.2,23.5,34.0,47.0,63.0];
  let hill_h=|r:f32,ang:f32|->f32{
   if r<17.4{-0.22}
   else if r<24.0{0.25+0.35*(ang*3.).sin()+0.20*(ang*5.).cos()}
   else if r<35.0{0.9+0.9*(ang*4.+0.5).sin()+0.5*(ang*7.).cos()}
   else if r<48.0{1.8+1.4*(ang*3.-0.4).sin()+0.8*(ang*6.).cos()}
   else{3.2+2.6*(ang*5.+0.8).sin().abs()+1.1*(ang*9.).cos()}
  };
  let ring_col=|r:f32,h:f32|->u32{
   if r<17.4{0x3ab6e8}
   else if r<25.0{0x57a83e}
   else if r<36.0{0x428f47}
   else if r<49.0{0x32784e}
   else if h>5.0{0xc8e4f7}
   else{0x4c799e}
  };
  let haze_on=self.building;
  for q in 0..4{
   let s_start=q*(segs/4);
   let s_end=(q+1)*(segs/4);
   for ri in 0..rings.len()-1{
    let r0=rings[ri];let r1=rings[ri+1];
    let bi=self.ensure_batch((s_end-s_start)*4,(s_end-s_start)*6);
    let m=&mut self.batches[bi];
    for s in s_start..s_end{
     let a0=s as f32/segs as f32*TAU;
     let a1=(s+1) as f32/segs as f32*TAU;
     let h00=hill_h(r0,a0);let h10=hill_h(r1,a0);
     let h11=hill_h(r1,a1);let h01=hill_h(r0,a1);
     let p=[
      vec3(a0.sin()*r0,h00,-a0.cos()*r0),
      vec3(a0.sin()*r1,h10,-a0.cos()*r1),
      vec3(a1.sin()*r1,h11,-a1.cos()*r1),
      vec3(a1.sin()*r0,h01,-a1.cos()*r0),
     ];
     let n=(p[1]-p[0]).cross(p[3]-p[0]).normalize_or_zero();
     let n=if n.y<0.{-n}else{n};
     let tone=ring_col(r1,(h10+h11)*0.5);
     let c=Self::lit_color((p[0]+p[2])*0.5,n,color(tone),tone,haze_on);
     let uv_tag=if r0<17.0{vec2(-2.,0.)}else{Vec2::ZERO};
     let start=m.vertices.len() as u16;
     for j in 0..4{m.vertices.push(vtx(p[j],uv_tag,c,n,0.06))}
     for v in [0,1,2,0,2,3]{m.indices.push(start+v)}
    }
   }
   self.flush_static();
  }

  // Two uneven ridgelines give the distant horizon depth as the camera moves.
  for layer in 0..2 {
   let radius=if layer==0{102.}else{74.};
   let point=|i:usize| {
    let a=(i%192) as f32*TAU/192.;
    let k=a+layer as f32*2.17;
    let ridge=1.-(k*6.+(k*3.).cos()).sin().abs();
    let h=if layer==0{15.+ridge*17.}else{7.+ridge*8.};
    forward(a)*(radius+4.*(k*17.).sin())+Y*(h+2.*(k*13.).sin()+1.3*(k*37.).sin())
   };
   for i in 0..192{
    let a=point(i);
    let b=point(i+1);
    let slope=(b.y-a.y).clamp(-2.,2.);
    let tone=match (layer,slope>0.) {
     (0,true)=>0xb6ccdf,(0,false)=>0x91b3d4,
     (_,true)=>0x83abc2,_=>0x7198b2
    };
    let bi=self.ensure_batch(8,12);
    let mesh=&mut self.batches[bi];
    let foot=|p:Vec3|vec3(p.x*0.86,-2.,p.z*0.86);
    let line=|p:Vec3|if layer==0{p.lerp(foot(p),((p.y-20.)*0.017).clamp(0.,0.25))}else{p};
    quad(mesh,[foot(a),foot(b),line(b),line(a)],[Vec2::ZERO;4],color(tone));
    for v in mesh.vertices.iter_mut().rev().skip(2).take(2){v.color=color(0xc5dfeb).into()}
    if layer==0 && a.y.max(b.y)>20. {
     quad(mesh,[line(a),line(b),b,a],[Vec2::ZERO;4],color(if slope>0.{0xfff4e1}else{0xd7e8f8}));
    }
    if i%48==47{self.flush_static()}
   }
  }

  // 3. Varied castle towers (grouped into 4 quadrants for tight batching + culling)
  for (idx,(x,z,rad,ht,roof_col)) in TOWERS.iter().copied().enumerate(){
   let p=vec3(x,-0.4,z);
   self.add(COLUMN,p,vec3(rad*1.12,0.75,rad*1.12),I,0xbba282);
   self.add(TOWER,p+Y*0.35,vec3(rad,ht,rad),I,0xf2d3a3);
   self.add(RING,p+Y*(ht*0.71+0.35),vec3(rad*0.82,0.74,rad*0.82),I,0xad7962);
   self.add(RING,p+Y*(ht*0.94+0.35),vec3(rad*0.95,0.94,rad*0.95),I,0xf7e2bd);
   self.add(RING,p+Y*(ht+0.26),vec3(rad*1.035,1.05,rad*1.035),I,0x374f7b);
   self.add(ROOF,p+Y*(ht+0.25),vec3(rad*1.18,ht*0.68,rad*1.18),I,roof_col);
   let tip_y=ht+0.25+ht*0.68;
   for (height,radius) in [(0.16,0.84),(0.40,0.55),(0.64,0.31)] {
    self.add(RING,p+Y*(ht+0.25+ht*0.68*height),vec3(rad*radius,0.52,rad*radius),I,0x344e77);
   }
   self.add(RING,p+Y*(tip_y-ht*0.105),vec3(rad*0.21,0.58,rad*0.21),I,GOLD);
   self.ball_lod(p+Y*tip_y,Vec3::splat(0.22),GOLD);
   self.rod(p+Y*tip_y,p+Y*(tip_y+1.25),0.04,GOLD);
   for j in 0..12{
    let d=forward(j as f32*PI/6.);
    self.ball_tiny(p+Y*(ht*0.72)+d*(rad*0.79),vec3(0.13,0.38,0.13),0x354263);
   }
   // Climbing ivy drapes on castle towers
   for v in 0..3{
    let va=idx as f32*1.4+v as f32*2.1;
    let vd=forward(va);
    let vr=Quat::from_rotation_y(-va);
    let ivy_y=0.9+v as f32*(ht*0.26);
    self.add(IVY,p+vd*(rad*0.84)+Y*ivy_y,vec3(0.55,1.35,0.45),vr,[0x347c48,0x4ea344,0x67b84a][v]);
   }
   if idx%2==1{self.flush_static();}
  }

  // 4. Varied broadleaf oaks, pine groves & mossy boulders on outer banks (clustered per quadrant)
  for q in 0..4{
   for i in (q*5)..((q+1)*5){
    let ang=i as f32*TAU/20.+0.16;
    let dist=19.2+(i as f32*1.7).sin()*2.4;
    let p=vec3(ang.sin()*dist,hill_h(dist,ang)-0.2,-ang.cos()*dist);
    if i%3==0{
     let s=2.1+((i as f32)*2.3).cos().abs()*1.2;
     let tilt=Quat::from_rotation_z(((i as f32)*3.1).sin()*0.06);
     self.rod(p,p+Y*2.,0.23,0x644536);
     self.add(TREE,p+Y*1.25,vec3(s,s*2.75,s),tilt,0x235f50);
     for k in 0..8 {
         let ang=k as f32*2.4;
         let level=k as f32/9.;
         let sz=s*(1.-level*0.58);
         let branch=p+Y*(1.2+level*s*2.05)+forward(ang)*(sz*0.60);
         self.add(TREE,branch,vec3(sz*0.54,sz*0.98,sz*0.54),
             Quat::from_rotation_y(-ang)*Quat::from_rotation_x(-0.23),[0x327c57,0x468758,0x3b7550][k%3]);
     }
    }else{
     let ht=3.6+((i as f32)*1.9).cos()*1.3;
     let lean=forward(ang+1.2)*0.35;
     self.rod(p,p+Y*ht+lean,0.30,0x734028);
     let greens=[0x296956,0x8fb84e,0x518e47,0xb6cc63,0x398361,0x65a349];
     for j in 0..7{
      let u=j as f32*1.68+i as f32;
      let r_can=if j==6{0.}else{1.15};
      let y_can=if j==6{ht+1.35}else{ht+u.cos()*0.45+0.4};
      let crown=p+lean+forward(u)*r_can+Y*y_can;
      self.rod(p+Y*(ht*0.54),crown,0.13,0x734028);
      let c_rot=Quat::from_rotation_y(u*1.3+i as f32)*Quat::from_rotation_x((u+j as f32).sin()*0.14);
      self.add(FOLIAGE,crown-Y*0.45,vec3(1.58,1.25,1.58),c_rot,greens[(i+j)%6]);
      for n in 0..2 {
          let leaf=crown+forward(u+n as f32*2.6)*0.95+Y*(0.28+0.32*(u+n as f32).sin());
          self.add(FOLIAGE,leaf-Y*0.25,vec3(0.95,0.72,0.95),Quat::from_rotation_y(u+n as f32),greens[(i+j+n+1)%6]);
      }
     }
    }
    if i%2==0{
     let rp=p+forward(ang+0.6)*1.8;
     self.add(ROCK,rp,vec3(0.95,0.65,0.85),Quat::from_rotation_y(ang),0x8f949b);
    }
   }
   for i in (q*6)..((q+1)*6){
    let ang=i as f32*TAU/24.+0.08;
    let dist=27.5+(i as f32*2.1).cos()*4.5;
    let p=vec3(ang.sin()*dist,hill_h(dist,ang)-0.3,-ang.cos()*dist);
    let s=1.65+(i as f32*1.3).sin().abs()*0.95;
    self.add(TREE,p,vec3(s,s*3.0,s),I,[0x24705a,0x1f624e,0x2b7556][i%3]);
   }
   // Wind-swept meadow grass tufts & wildflowers across the emerald valley hills (GPU-animated in toon.rs)
   let ang_start=q as f32*PI*0.5+0.12;
   let ang_end=(q+1) as f32*PI*0.5-0.12;
   for g in 0..100{
    let u=g as f32/99.;
    let ang=ang_start+(ang_end-ang_start)*u+((g as f32*3.7).sin()*0.025);
    let r_g=17.6+((g as f32*2.9).cos()*0.5+0.5)*8.4;
    let gp=vec3(ang.sin()*r_g,hill_h(r_g,ang)-0.04,-ang.cos()*r_g);
    let gh=0.44+((g as f32*5.1).sin()*0.5+0.5)*0.48;
    self.grass_tuft(gp,ang+g as f32*1.1,gh);
    if g%5==0{
     let f_col=[0xffdc5e,0x8ae2ff,0xff8b94,0xfff3d1][(g/5)%4];
     self.ball_tiny(gp+Y*(gh*0.72),Vec3::splat(0.085),f_col);
    }
   }
   self.flush_static();
  }
 }
 fn weapon(&mut self,at:Vec3,rot:Quat,which:u8,pull:f32,scale:f32){
 let pt=|x,y,z|at+rot*vec3(x,y,z)*scale;
 if which==1{
 self.rod(pt(0.,-0.18,0.),pt(0.,0.17,0.),0.035*scale,TAN);
 self.add(BLADE,pt(0.,0.14,0.),vec3(0.124,0.968,0.154)*scale,rot,0x16304b);
   self.add(BLADE,pt(0.,0.15,0.),vec3(0.106,0.942,0.21)*scale,rot,0xe6f8ff);
   for side in [-1.,1.]{
       self.rod(pt(0.,0.22,side*0.065),pt(0.,0.86,side*0.055),0.013*scale,0x238ab4);
   }
 self.rod(pt(-0.21,0.14,0.),pt(0.21,0.14,0.),0.035*scale,GOLD);
 for k in [-1.,1.]{self.ball(pt(k*0.2,0.145,0.),Vec3::splat(0.048*scale),GOLD)}
 self.ball(pt(0.,0.14,0.),Vec3::splat(0.085*scale),GOLD);
 self.ball(pt(0.,0.14,0.064),Vec3::splat(0.048*scale),0x0e9df4);
 self.ball(pt(0.,-0.16,0.),Vec3::splat(0.061*scale),GOLD)
 }else if which==3{
     let tip=pt(0.,1.,-0.11);
     self.rod(pt(0.,-0.2,0.),pt(0.,0.34,0.),0.036*scale,TAN);
     self.rod(pt(0.,0.32,0.),tip,0.02*scale,0x4b2a25);
     self.ball_lod(pt(0.,0.15,0.),Vec3::splat(0.054*scale),GOLD);
     self.ball_lod(tip,Vec3::splat(0.03*scale),GOLD);
 }else if which==2{
 for side in [-1.,1.]{
 let mut prev=at;
 for j in 1..=10{let a=j as f32*0.1;let next=pt(0.,a*0.63*side,0.27*a*a+0.055*pull*a);
 self.rod(prev,next,(0.041-0.019*a)*scale,if j==2||j>8{GOLD}else{TAN});prev=next}
 self.rod(prev,pt(0.,0.,0.27+pull*0.44),0.006*scale,SNOW);
 }
 if pull>0.{
  let pt_arrow=pt(0.,0.,-0.48+pull*0.4);
  let tip_arrow=pt(0.,0.,0.27+pull*0.44);
  self.rod(pt_arrow,tip_arrow,0.015*scale,TAN);
  self.add(GEM,pt_arrow,Vec3::splat(0.032*scale),rot*Quat::from_rotation_x(PI*0.5),SILVER);
  self.ball(tip_arrow,Vec3::splat(0.036*scale),0xf32641);
 }
 }
 }
 fn line_to_float(&mut self,tip:Vec3,p:&Hero){
     if let Some((bob,_))=p.float{
         for i in 0..8 {
             let point=|j:i32|{let u=j as f32/8.;tip.lerp(bob,u)-Y*(0.48*u*(1.-u))};
             self.rod(point(i),point(i+1),0.009,INK);
         }
         self.ball_lod(bob,Vec3::splat(0.087),0xef3936);
         self.ball_lod(bob+Y*0.052,Vec3::splat(0.064),SNOW);
     }
 }
 fn trail(&mut self,step:usize,time:f32){
     use crate::course::*;
     for i in step.saturating_sub(10)..=(step+34).min(FINISH){
         let (pos,w)=platform(i);
         let checkpoint=i%INTERVAL==0;
         let trim=if checkpoint{GOLD}else if i==step+1{0x54fbd6}else{0x487485};
         let stone=if checkpoint{0xf8dc97}else if i==step+1{0x94ffe5}else{[0xd4ddcf,0xd3d5ed,0xf0d6b1][(i/10)%3]};
         self.block_box(pos-Y*0.32,vec3(w*0.91,0.43,w*0.91),0x2c415e);
         self.block_box(pos-Y*0.14,vec3(w,0.1,w),trim);
         self.block_box(pos-Y*0.05,vec3(w,0.1,w),stone);
         self.add(GEM,pos-Y*0.95,vec3(0.46,0.9,0.46),I,trim);
         if i<FINISH {
             let d=platform(i+1).0-pos;
             let f=vec3(d.x,0.,d.z).normalize();
             let tip=pos+Y*0.024+f*0.36;
             for side in [-1.,1.]{
                 self.rod(tip,tip-f*0.38+f.cross(Y)*side*0.32,0.04,0x174263);
             }
         }
         if checkpoint{
             for sign in [-1.,1.]{
                 let post=pos+pos.xz().normalize().extend(0.).xzy()*sign*1.42;
                 self.add(COLUMN,post,vec3(0.14,1.3,0.14),I,0x28435a);
                 self.add(GEM,post+Y*(1.62+0.09*(time*2.+sign).sin()),vec3(0.18,0.36,0.18),Quat::from_rotation_y(time),GOLD);
             }
         }
     }
 }
 fn foot_local(anim:&AnimState,move_dir:Vec2,move_blend:f32,run_blend:f32,idle_sway:f32,air_vy:f32,side:f32)->(Vec3,f32,f32){
  let lat_half=0.079;
  let fwd_half=0.355;
  let phase=(anim.stride_phase+if side>0.{0.}else{PI}).rem_euclid(TAU);
  let (sweep,lift)=if phase<PI{
   (-phase.cos(),phase.sin().powf(0.85)*(0.125+0.105*run_blend))
  }else{
   let u=(phase-PI)/PI;
   (1.-2.*u,0.)
  };
  // Stance width 0.125 > lat_half 0.079 guarantees feet never cross the centerline during strafing
  let ground_foot=vec3(
   0.125*side+idle_sway*0.3+move_dir.x*lat_half*sweep*move_blend,
   0.105+lift*move_blend,
   move_dir.y*fwd_half*sweep*move_blend
  );
  let air_foot=vec3(
   0.125*side,
   0.105+if side>0.{0.16*air_vy.max(0.)+0.04}else{0.06}+(-air_vy).max(0.)*0.03,
   if side>0.{-0.14*air_vy.max(0.)}else{0.18}
  );
  (ground_foot.lerp(air_foot,anim.air_blend),lift,phase)
 }
 pub fn showcase(&mut self,skin:usize,mode:usize,time:f32){
     let mut hero=Hero::new(0,String::new(),skin);
     hero.pos=Vec3::ZERO;
     hero.yaw=PI-0.34+0.15*(time*0.54).sin();
     hero.pitch=-0.02;
     hero.gear[0]=if mode==1{2}else{1};
     let scene=World{p:vec![hero.clone()],..Default::default()};
     self.render(&scene,&hero,3,time,0.);
 }

 pub fn render(&mut self,w:&World,me:&Hero,view:u8,time:f32,extra:f32)->Camera3D{
 let f=look(me.yaw,me.pitch);let right=forward(me.yaw+PI*0.5);let up=right.cross(f);
 let sway=me.gait.sin()*(me.vel.xz().length()/5.).min(1.);
 let eye=me.eye()+Y*(sway*0.013);
 let mut cam=Camera3D{position:eye,target:eye+f,up:Y,fovy:(68.+extra).to_radians(),z_far:150.,z_near:0.025,..Default::default()};
 if view==3{
     let ratio=screen_width()/screen_height().max(1.);
     let arm=4.42*(1.7778/ratio).max(1.);
     let offset=-0.29;
     cam.position=vec3(offset,1.36,arm);
     cam.target=vec3(offset,0.91,0.);
     cam.fovy=41.0f32.to_radians();
 }else if view!=0{
 let back=if view==1{-1.}else{1.};
 let mut arm=f*back*4.75+Y*0.94+right*0.78;
 if me.course.is_none(){for j in [0,2]{if (eye[j]+arm[j]).abs()>10.05{arm*=((10.05*arm[j].signum()-eye[j])/arm[j]).clamp(0.15,1.)}}}
 cam.position=eye+arm;cam.position.y=cam.position.y.max(0.32);
 cam.target=if view==1{eye+f*if me.weapon()==2{9.}else{3.}}else{eye-Y*0.38};
 }
 self.sky.draw(&cam,time);
 set_camera(&cam);
 self.toon.begin(cam.position,time,true);
 draw_mesh(&self.floor);
 let cam_dir=(cam.target-cam.position).normalize_or_zero();
 let aspect=screen_width()/screen_height().max(1.);
 let half_diag=((cam.fovy*0.5).tan()*(1.+aspect*aspect).sqrt()).atan()+0.12;
 let cos_lim=half_diag.cos();
 let sin_lim=half_diag.sin().max(0.1);
 let mut static_drawn=0usize;
 for b in &self.static_world{
  let to=b.center-cam.position;
  let fwd=to.dot(cam_dir);
  if fwd+b.radius<cam.z_near{continue}
  let u=to+cam_dir*(b.radius/sin_lim);
  let u_len=u.length();
  if u_len>0.001&&u.dot(cam_dir)<u_len*cos_lim{continue}
  draw_mesh(&b.mesh);
  static_drawn+=1;
 }
 self.begin_batches();
 let dt=if self.last_time>0.{(time-self.last_time).clamp(0.0005,0.05)}else{1./60.};
 self.last_time=time;
 // Animated courtyard banners, swaying blossoms, lantern flames & atmospheric motes
 for (i,&(bx,bz,rad,ht,_)) in TOWERS.iter().enumerate(){
  let base_rot=Quat::from_rotation_y((-bx).atan2(-bz)+PI);
  let col=[0x166e83,0x274996,0xa83241,0x164c8a][i%4];
  let anchor=vec3(bx,ht*0.69,bz)+base_rot*vec3(0.,0.,-rad*0.96);
  let bar=base_rot*Vec3::X*0.53;
  self.rod(anchor-bar,anchor+bar,0.035,GOLD);
  let mut bpos=anchor;
  let mut rows=[(anchor,base_rot,0.28);5];
  for seg in 0..5{
   let u=seg as f32;
   let wave=(time*2.6-u*0.85+bx).sin()*0.14;
   let srot=base_rot*Quat::from_rotation_x(-0.08-wave);
   rows[seg]=(bpos,srot,if seg==4{0.01}else{0.41});
   bpos+=srot*vec3(0.,-0.42,0.);
  }
  self.cape(rows,col);
  self.add(GEM,rows[1].0+base_rot*vec3(0.,-0.15,-0.045),vec3(0.175,0.31,0.05),base_rot,GOLD);
 }
 for i in 0..20{
  let side=i/5;let k=(i%5) as f32*2.-4.;
  let dir=forward(side as f32*PI*0.5);let right=forward(side as f32*PI*0.5+PI*0.5);
  let base=dir*11.35+right*k+Y*0.58;
  let sway=(time*2.2+i as f32*0.9).sin();
  let flower_col=[0xffd24a,0xff7b89,0xb99aff,0xfff1c7][i%4];
  self.flower(base,sway,flower_col);
 }
 for sx in [-10.75,10.75]{for sz in [-10.75,10.75]{
  let pulse=0.11+0.025*(time*7.5+sx+sz).sin();
  self.ball_tiny(vec3(sx,2.02,sz),Vec3::splat(pulse),0xffc857);
  // Warm golden lantern glow halo
  let bi=self.ensure_batch(4,6);
  let m=&mut self.batches[bi];
  let hc=Color::new(1.,0.82,0.42,0.22);
  let lp=vec3(sx,2.02,sz);
  let r_h=0.34;
  quad(m,[lp-right*r_h-up*r_h,lp+right*r_h-up*r_h,lp+right*r_h+up*r_h,lp-right*r_h+up*r_h],[Vec2::ZERO;4],hc);
 }}
 // Wind-carried golden-green leaves & blossom petals drifting across the courtyard
 for i in 0..24{
  let fi=i as f32;
  let cyc=(time*0.14+fi*0.17).fract();
  let drift=-10.5+cyc*21.0;
  let mx=drift+(time*1.3+fi*2.1).sin()*1.4;
  let mz=(fi*2.3-10.0)+(time*1.1+fi*1.7).cos()*1.8;
  let my=0.9+((time*1.6+fi*1.3).sin()*0.5+0.5)*2.6;
  let col=[0xfff1c7,0xffb3c1,0xa8e05f,0xffe07d][i%4];
  self.add(ORB_TINY,vec3(mx,my,mz),vec3(0.052,0.014,0.028),Quat::from_rotation_y(time*2.+fi)*Quat::from_rotation_z(time*1.5),col);
 }
 // Wind Waker stylized moat wave glints & perimeter swirling wind ribbons (kept clear of crosshair)
 for i in 0..16{
  let a=i as f32*TAU/16.+time*0.18;
  let r_w=13.2+2.6*((i as f32*1.7+time*0.6).sin()*0.5+0.5);
  let wp=vec3(a.sin()*r_w,-0.38,-a.cos()*r_w);
  let wdir=vec3(a.cos(),0.,a.sin());
  let bi=self.ensure_batch(4,6);
  let m=&mut self.batches[bi];
  let w_col=Color::new(0.86,0.98,1.0,0.68);
  let perp=vec3(a.sin(),0.,-a.cos())*0.16;
  quad(m,[wp-wdir*0.95-perp,wp+wdir*0.95-perp,wp+wdir*0.95+perp,wp-wdir*0.95+perp],[Vec2::ZERO;4],w_col);
 }
 if view!=0||me.course.is_none(){
  for g in 0..2{
   let cyc=(time*0.38+g as f32*0.5).fract();
   let ang=cyc*TAU+g as f32*PI;
   let rad=11.6+1.2*(cyc*PI).sin();
   let base_y=2.8+g as f32*1.1+(cyc*TAU).sin()*0.4;
   let bi=self.ensure_batch(16,36);
   let m=&mut self.batches[bi];
   let off=m.vertices.len() as u16;
   for s in 0..6{
    let u=s as f32/5.;
    let sa=ang-u*0.65;
    let p=vec3(sa.sin()*rad,base_y+(u*PI*2.).sin()*0.22,-sa.cos()*rad);
    let alpha=(u*PI).sin()*0.24*(cyc*PI).sin();
    let wc=Color::new(0.95,0.99,1.0,alpha);
    m.vertices.push(Vertex::new2(p-Y*0.07,Vec2::ZERO,wc));
    m.vertices.push(Vertex::new2(p+Y*0.07,Vec2::ZERO,wc));
   }
   for s in 0..5u16{
    let i0=off+s*2;
    m.indices.extend_from_slice(&[i0,i0+1,i0+3,i0,i0+3,i0+2]);
   }
  }
 }
 if let Some(i)=me.course{self.trail(i,time)}
 self.anims.retain(|id,_|w.p.iter().any(|p|p.id==*id));
 for p in &w.p{
  if p.course.is_some()!=me.course.is_some(){continue}
  if p.id!=me.id&&if me.enemy==0{p.enemy!=0}else{p.id!=me.enemy}{continue}
  let mut anim=self.anims.remove(&p.id).unwrap_or_default();
  let mut local=p.clone();
  local.pos.y-=p.floor_height();
  let landed=anim.step(&local,dt);
  if landed{
   for k in 0..4{
    let a=k as f32*PI*0.5+0.4;
    self.spawn_puff(p.pos+Y*0.08,vec3(a.cos()*1.4,0.55,a.sin()*1.4),0.16,0.34);
   }
  }else if anim.smooth_vel.length()>4.6&&local.pos.y<=0.02&&((time*12.) as u32)%3==0&&p.id==me.id{
   self.spawn_puff(p.pos+Y*0.06,vec3(-p.vel.x*0.15,0.42,-p.vel.z*0.15),0.11,0.26);
  }
  if p.course.is_some(){
     if local.pos.y>=0.{self.soft_shadow(vec3(p.pos.x,p.floor_height()+0.01,p.pos.z),0.35,0.29,0.3)}
  }else{
  let shadow_scale=(1.-p.pos.y*0.14).clamp(0.45,1.);
  let shadow_alpha=(0.38-p.pos.y*0.08).clamp(0.12,0.38);
  let base=vec3(p.pos.x,0.013,p.pos.z);
  for i in 1..=5 {
      let t=i as f32/5.;
      self.soft_shadow(base+vec3(0.55,0.,1.)*(p.pos.y+t*1.72),0.46*shadow_scale,0.49*shadow_scale,shadow_alpha*0.73);
  }
  self.soft_shadow(vec3(p.pos.x,0.012,p.pos.z),0.56*shadow_scale,0.44*shadow_scale,shadow_alpha);
  }
  if p.id!=me.id||(view!=0&&cam.position.distance(eye)>1.05){
   self.hero(p,&anim,time,p.id==me.id);
   // Cel-shaded sword slash arc, bow charge sparkles & starburst hit sparks
   if p.attack>0.{
    let prog=1.-(p.attack/0.22).clamp(0.,1.);
    let arc_col=[0x5ae6ff,0x7cff7a,0xc97aff,0xff6b57][p.skin.min(3)];
    self.slash_arc(p.pos+Y*1.05,Quat::from_rotation_y(-p.yaw),prog,arc_col);
   }
   if p.charge>0.2{
    for k in 0..3{
     let a=time*6.+k as f32*TAU/3.;
     let sp=p.pos+Y*1.18+Quat::from_rotation_y(-p.yaw)*vec3(0.26+a.cos()*0.14,a.sin()*0.14,-0.45);
     self.ball_tiny(sp,Vec3::splat(0.032*p.charge),0x8cf4ff);
    }
   }
   if p.id!=me.id&&p.flash>0.29{
    let d=(0.5-p.flash)*3.5;
    for k in 0..6{
     let ang=k as f32*TAU/6.+p.flash*5.;
     let sp=p.pos+Y*1.12+vec3(ang.cos()*d,ang.sin()*0.45*d,ang.sin()*d);
     self.add(GEM,sp,Vec3::splat(0.065),Quat::from_rotation_z(ang)*Quat::from_rotation_y(time*4.),if p.crit{GOLD}else{SNOW});
    }
   }
  }
  self.anims.insert(p.id,anim);
  if let Some((o,_,item,_))=p.drop{self.weapon(o+Y*(0.25+0.07*(time*3.).sin()),Quat::from_rotation_y(time),item,0.,0.55)}
 }
 for b in &w.arrows{if b.owner==me.id||b.target==me.id{
 let d=b.v.normalize_or_zero();self.rod(b.pos,b.pos-d*0.66,0.022,TAN);self.ball(b.pos,Vec3::splat(0.052),SILVER);
 self.ball(b.pos-d*0.62,Vec3::splat(0.055),SNOW)
 }}
 if view==0{
 // Project the hand and gear as a close foreground layer. Near scenery and
 // opponents no longer cut through the blade when the camera moves.
 let first=self.active_batches-1;
 let start=self.batches[first].vertices.len();
 let item=if me.course.is_some(){0}else if me.enemy==0 {1}else{me.weapon()};
 let skin=me.skin.min(3);
 let cloth=[0x2051bc,0x08744f,0x792dcc,0xc12e38][skin];
 let arm_col=[SILVER,0x3b9862,0x924ace,0xf18827][skin];
 let phase=1.-(me.attack/0.22).clamp(0.,1.);
 let swing=(phase*PI).sin();
 let tilt=if me.blocking{0.62}else{0.27+swing*0.43};
 let anchor=eye+right*(0.396-swing*0.126+0.019*sway)+f*(0.61+me.charge*0.18+swing*0.12)-up*(0.286-0.035*swing+0.028*sway.abs()+0.004*(time*2.7).sin());
 let turn=Quat::from_rotation_y(-me.yaw)*Quat::from_rotation_x(me.pitch);
 let r=turn*Quat::from_rotation_z(if me.blocking{1.12}else{0.285+swing*0.89})*Quat::from_rotation_x(-tilt);
 self.weapon(anchor,r,item,me.charge,if item==1{0.594}else{0.54});
 let elbow=eye+right*0.39-up*0.40+f*0.21;
 let wrist=elbow.lerp(anchor,0.78);
 self.rod(elbow,wrist,0.078,cloth);
 self.rod(elbow.lerp(anchor,0.54),wrist,0.081,arm_col);
 self.rod(elbow.lerp(anchor,0.70),wrist,0.083,GOLD);
 self.rod(wrist,anchor,0.059,INK);
 self.ball(anchor,Vec3::splat(0.073),if skin==0{SILVER}else{TAN});
 for (index,batch) in self.batches[first..self.active_batches].iter_mut().enumerate(){
     let skip=if index==0{start}else{0};
     for v in &mut batch.vertices[skip..] {
         let delta=v.position-eye;
         let horizontal=delta.dot(right);
         let fit=(screen_width()/screen_height().max(1.)/1.45).min(1.);
         v.position=eye+(delta+right*horizontal*(fit-1.))*0.21;
     }
 }
 if item==3{self.line_to_float(anchor+r*vec3(0.,0.54,-0.0594),me);}
 }
  // Update & render stylized cel-shaded dust puffs
  for i in 0..24{
   if self.puffs[i].life<=0.{continue}
   self.puffs[i].age+=dt;
   if self.puffs[i].age>=self.puffs[i].life{self.puffs[i].life=0.;continue}
   let ppos=self.puffs[i].pos+self.puffs[i].vel*self.puffs[i].age;
   let u=self.puffs[i].age/self.puffs[i].life;
   let s=self.puffs[i].sz*(0.7+u*1.1)*(1.-u*0.65);
   self.ball_tiny(ppos,Vec3::splat(s),SNOW);
  }
  for m in &self.batches[..self.active_batches]{draw_mesh(m)}
 self.toon.end();
 if self.bench_on{
  self.bench_ring[self.bench_len%60]=get_frame_time();
  self.bench_len+=1;
  if self.bench_len%60==0{
   let mut sorted=self.bench_ring;
   sorted.sort_by(|a,b|a.total_cmp(b));
   let avg=sorted.iter().sum::<f32>()/60.;
   let p95=sorted[57];
   let max=sorted[59];
   let static_tris:usize=self.static_world.iter().map(|b|b.mesh.indices.len()/3).sum();
   let dyn_tris:usize=self.batches[..self.active_batches].iter().map(|m|m.indices.len()/3).sum();
   let report=format!(
    "frames={} avg_ms={:.2} fps={:.1} p95_ms={:.2} max_ms={:.2} static_drawn={}/{} static_tris={} dyn_batches={} dyn_tris={}\n",
    self.bench_len,avg*1000.,1./avg.max(0.0001),p95*1000.,max*1000.,static_drawn,self.static_world.len(),static_tris,self.active_batches,dyn_tris
   );
   let _=std::fs::write("bench-report.txt",report);
  }
 }
 set_default_camera();cam
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn landing_triggers_once_per_jump_across_framerates(){
  for fps in [30,60,120,144,240]{
   let dt=1./fps as f32;
   let mut h=Hero::new(1,"Test".into(),0);
   h.pos=Vec3::ZERO;
   let mut anim=AnimState::default();
   let mut sim_pos_y=0.0f32;
   let mut sim_vel_y=8.8f32;
   let mut acc=0.0f32;
   let mut triggers=0usize;
   let total_frames=fps*2;
   for _ in 0..total_frames{
    acc+=dt;
    while acc>=STEP{
     sim_vel_y-=31.*STEP;
     sim_pos_y+=sim_vel_y*STEP;
     if sim_pos_y<0.{sim_pos_y=0.;sim_vel_y=0.;}
     acc-=STEP;
    }
    // Mirror main.rs motion() interpolation of rendered pos.y while vel.y comes from sim
    h.pos.y+= (sim_pos_y-h.pos.y)*(1.-(-dt*73.).exp());
    h.vel.y=sim_vel_y;
    if anim.step(&h,dt){triggers+=1;}
   }
   assert_eq!(triggers,1,"expected 1 landing trigger at {fps} FPS, got {triggers}");
  }
 }
 #[test]
 fn strafing_legs_never_cross(){
  let mut anim=AnimState::default();
  anim.air_blend=0.;
  for dir_x in [-1.0f32,1.0,-0.707,0.707]{
   let dir_y=if dir_x.abs()<0.9{-0.707}else{0.};
   let move_dir=vec2(dir_x,dir_y).normalize();
   for step in 0..64{
    anim.stride_phase=step as f32/64.*TAU;
    let (left,_,_)=Graphics::foot_local(&anim,move_dir,1.,0.5,0.012,0.,-1.);
    let (right,_,_)=Graphics::foot_local(&anim,move_dir,1.,0.5,0.012,0.,1.);
    assert!(left.x < -0.04 && right.x > 0.04 && left.x < right.x,
     "legs crossed for dir {:?} at phase {}: left.x={}, right.x={}",move_dir,anim.stride_phase,left.x,right.x);
   }
  }
 }
 #[test]
 fn clamped_position_stops_stride_even_with_nonzero_vel(){
  let mut h=Hero::new(1,"Wall".into(),0);
  h.pos=vec3(9.7,0.,0.);
  h.vel=vec3(5.8,0.,0.);
  let mut anim=AnimState::default();
  anim.step(&h,1./60.);
  for _ in 0..20{anim.step(&h,1./60.);}
  assert!(anim.smooth_vel.length()<0.01,"smooth_vel did not decay when position stopped: {:?}",anim.smooth_vel);
 }
}
