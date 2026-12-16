mod choreography;
mod action;
mod trail;
mod sky;
mod valley;
mod keep;
mod gear;
mod shadow;
mod contact;
mod toon;
#[cfg(not(skinned))]
mod characters;
#[cfg(not(skinned))]
mod motion;
#[cfg(skinned)]
#[path="graphics/rig.rs"]
mod motion;
use macroquad::prelude::*;
use crate::game::*;
use std::collections::HashMap;
use std::f32::consts::{PI,TAU};
pub fn color(hex:u32)->Color{Color::from_hex(hex)}
fn aim_point(me:&Hero)->Vec3 {
 let focus=match me.weapon(){2=>14.,3=>6.,_=>REACH};
 me.eye()+look(me.yaw,me.pitch)*focus
}
// Use a real repeat sampler so the GPU can choose a continuous mip level
// across tile edges. This avoids high-frequency flicker during fast strafes.
fn surface(tex:&Texture2D,repeat:bool){
 use macroquad::miniquad::{MipmapFilterMode,TextureWrap};
 let id=tex.raw_miniquad_id();
 // SAFETY: only called during setup on the render thread, before submitting meshes.
 let gfx=unsafe{macroquad::window::get_internal_gl()};
 if repeat{gfx.quad_context.texture_set_wrap(id,TextureWrap::Repeat,TextureWrap::Repeat);}
 gfx.quad_context.texture_generate_mipmaps(id);
 gfx.quad_context.texture_set_filter(id,FilterMode::Linear,MipmapFilterMode::Linear);
}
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
#[cfg(not(skinned))]
const BALL:usize=0;
const CAP:usize=1;
#[cfg(not(skinned))]
const RING:usize=2;
#[cfg(not(skinned))]
const HAT:usize=5;

const GEM:usize=9;
#[cfg(not(skinned))]
const PAULDRON:usize=10;
#[cfg(not(skinned))]
const EAR:usize=11;
#[cfg(not(skinned))]
const QUIVER:usize=12;
const ORB_LOD:usize=15;
const ORB_TINY:usize=16;
const ARROW_SHAFT:usize=21;
const ARROW_HEAD:usize=22;
const ARROW_FLETCHING:usize=23;
const ARROW_NOCK:usize=24;
const GOLD:u32=0xffbf38;const SILVER:u32=0xc5ddfc;const INK:u32=0x201a37;const TAN:u32=0x975536;const SNOW:u32=0xfff1c7;
const I:Quat=Quat::IDENTITY;
const Y:Vec3=Vec3::Y;
const MAX_BATCH_VERTS:usize=9800;
const MAX_BATCH_INDICES:usize=4960;
// Pre-normalized directional sun & specular half-vector
const SUN_DIR:Vec3=Vec3::new(-0.46976,0.81959,-0.32983);
const SPEC_DIR:Vec3=Vec3::new(-0.62344,0.74411,0.24133);
const SHADOW_RING:[(f32,f32);12]=[
 (1.0,0.0),(0.8660254,0.5),(0.5,0.8660254),(0.0,1.0),
 (-0.5,0.8660254),(-0.8660254,0.5),(-1.0,0.0),(-0.8660254,-0.5),
 (-0.5,-0.8660254),(0.0,-1.0),(0.5,-0.8660254),(0.8660254,-0.5),
];
// Keep the first-person pose, full actor and shadow on the same equipment.
fn equipment(p: &Hero) -> u8 {
    if p.course.is_some() || p.build_mode {
        0
    } else if p.enemy == 0 && p.id != 0 {
        1
    } else {
        p.weapon()
    }
}
#[derive(Clone,Copy,Default)]
struct AnimState{
 build:Option<(u8,f32)>,
 action:action::Action,
 prev_pos:Vec3,
 hit_direction:Vec3,
 last_flash:f32,
 last_rod:bool,
 hit_strength:f32,
 hit_age:f32,
 hit_flight:f32,
 catch_side:f32,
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
  {
   if !self.init || p.pos.distance_squared(self.prev_pos)>4.{self.action=action::Action::rested();}
   self.action.advance(p,dt,self.smooth_vel);
  }
  // Preserve the launch direction even after floor friction removes the impulse.
  let rod=p.contact.filter(|hit|hit.kind==Kind::Rod);
  let interrupted=rod.is_some()&&!self.last_rod;
  self.last_rod=rod.is_some();
  if interrupted || p.flash>self.last_flash || (!self.init && p.impact_time>0.) {
   self.hit_direction=p.kb.xz().normalize_or_zero().extend(0.).xzy();
   if self.hit_direction.length_squared()<0.01{
       self.hit_direction=p.contact.map_or(-forward(p.yaw),|hit|-hit.normal);
   }
   self.hit_strength=if interrupted{0.65}else if p.blocking{0.52}else if p.crit{1.12}else{1.};
   self.hit_age=rod.map_or((0.5-p.flash).max(0.),|hit|hit.age);
   // Keep the same recovery foot as the player turns in the air.
   let local=Quat::from_rotation_y(p.yaw)*self.hit_direction;
   self.catch_side=if local.x.abs()>0.25{local.x.signum()}else if local.z>=0.{1.}else{-1.};
   let (mut y,mut speed)=(p.pos.y,p.vel.y);
   let mut flight=self.hit_age;
   for _ in 0..24 {
       let dt=if speed<0.{(y/(-speed)).min(0.05)}else{0.05};
       flight+=dt;y+=speed*dt;
       if y<=0.0001{break}
       speed=(speed-1.6)*0.98;
   }
   self.hit_flight=flight.clamp(0.23,0.94);
  }else if self.hit_strength>0.{
   self.hit_age=if p.flash>0.{0.5-p.flash}else{(self.hit_age+dt).min(1.4)};
   if self.hit_age>self.hit_flight+0.32{self.hit_strength=0.;}
  }
  self.last_flash=p.flash;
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
   let impact=(-self.air_vy_min).clamp(1.5,14.)*if p.flash>0.{0.019}else{0.042};
   if self.hit_strength>0. && p.impact_time==0. && self.hit_age>0.15 && self.hit_age<self.hit_flight+0.06 {
       self.hit_flight=self.hit_age;
   }
   self.land_vel+=impact*14.;
   self.land_cooldown=0.14;
   landed=true;
  }
  if grounded{self.air_vy_min=0.;}
  self.was_grounded=grounded;

  let acc=-150.*self.land_squash-19.*self.land_vel;
  self.land_vel+=acc*dt;
  self.land_squash=(self.land_squash+self.land_vel*dt).clamp(-0.04,0.22);

  // A damage launch uses its own brace, never the voluntary jumping clip.
  let target_air=if grounded||p.impact_time>0.{0.}else{1.};
  self.air_blend+=(target_air-self.air_blend)*(1.-(-14.*dt).exp());

  // Drive locomotion from actual rendered displacement so wall/obstacle blocking stops feet cleanly
  let disp_vel=if p.impact_time>0.||p.flash>0.16{
   p.vel.xz()
  }else{(p.pos-self.prev_pos).xz()/dt};
  self.smooth_vel+=(disp_vel-self.smooth_vel)*(1.-(-22.*dt).exp());
  if self.smooth_vel.length_squared()<0.002&&disp_vel.length_squared()<0.002{
   self.smooth_vel=Vec2::ZERO;
  }
  let horiz_speed=self.smooth_vel.length();
  let ground_factor=1.-self.air_blend*0.85;
  if horiz_speed>0.06{
   self.stride_phase=(self.stride_phase+horiz_speed*motion::cadence(horiz_speed)*dt*ground_factor).rem_euclid(TAU);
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
struct StaticBatch { mesh: Mesh, center: Vec3, extent: Vec3 }
impl StaticBatch {
    fn from_mesh(mesh:Mesh) -> Self {
        let mut lo=Vec3::splat(f32::MAX);
        let mut hi=Vec3::splat(f32::MIN);
        for v in &mesh.vertices {
            lo=lo.min(v.position);
            hi=hi.max(v.position);
        }
        Self {mesh, center:(lo+hi)*0.5, extent:(hi-lo)*0.5 + Vec3::splat(0.035)}
    }
}

// Cull a complete spatial batch only when its most favourable corner is
// outside a camera plane. The projection already includes aspect ratio,
// the user's FOV and the chase camera. No guessed view angles are required.
struct Frustum([Vec4;6]);
impl Frustum {
    fn new(cam:&Camera3D)->Self{
        use macroquad::camera::Camera;
        Self::from_view_projection(cam.matrix())
    }
    fn from_view_projection(matrix:Mat4)->Self{
        let m=matrix.transpose();
        let (x,y,z,w)=(m.x_axis,m.y_axis,m.z_axis,m.w_axis);
        Self([w+x,w-x,w+y,w-y,w+z,w-z])
    }
    fn sees(&self,b:&StaticBatch)->bool {
        self.0.iter().all(|p|p.dot(b.center.extend(1.)) + p.xyz().abs().dot(b.extent) >= 0.)
    }
}
pub struct Graphics{
 #[cfg(skinned)]
 actors:motion::Actors,
 parts:Vec<Shape>,
 batches:Vec<Mesh>,
 active_batches:usize,
 static_world:Vec<StaticBatch>,
 sky:sky::Sky,
 valley:valley::Valley,
 toon:toon::Toon,
 shadows:shadow::Moving,
 sun:shadow::Sun,
 floor:Mesh,
 anims:HashMap<u32,AnimState>,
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
 let parts=vec![part!("orb"),part!("cap"),part!("ring"),part!("tower"),part!("roof"),part!("hat"),part!("pine"),part!("blade"),part!("column"),part!("gem"),part!("pauldron"),part!("ear"),part!("quiver"),part!("rock"),part!("lantern"),part!("orb_lod"),part!("orb_tiny"),part!("foliage"),part!("baluster"),part!("arch"),part!("ivy"),part!("arrow_shaft"),part!("arrow_head"),part!("arrow_fletching"),part!("arrow_nock")];
 let sky=sky::Sky::new();
 let valley=valley::Valley::new();
 let toon=toon::Toon::new(&ground);
 surface(&ground,true);
 let mut floor=blank();floor.texture=Some(ground);
 // Vertex ambient occlusion around the perimeter complements the sunlight depth map.
 const GRID:u16=28;
 for j in 0..=GRID {
     for i in 0..=GRID {
         let uv=vec2(i as f32,j as f32)/GRID as f32;
         let xz=(uv*2.-1.)*(KEEP_RADIUS+2.);
         let shade=((xz.abs().max_element()-ARENA_LIMIT+2.)*0.15).clamp(0.,0.76);
         let tint=Color::new(0.89-0.55*shade,0.9-0.51*shade,0.93-0.46*shade,1.);
         floor.vertices.push(vtx(vec3(xz.x,0.,xz.y),uv,tint,Y,2.));
         if i<GRID && j<GRID {
             let k=j*(GRID+1)+i;
             let l=k+GRID+1;
             floor.indices.extend_from_slice(&[k,k+1,l+1,k,l+1,l]);
         }
     }
 }
 let bench_on=std::env::var_os("EMBER_BENCH").is_some();
 let mut s=Self{
 sun:shadow::Sun::default(),
 #[cfg(skinned)]
 actors:motion::Actors::new(),
 parts,batches:vec![blank()],active_batches:1,static_world:vec![],sky,valley,toon,shadows:shadow::Moving::new(),floor,anims:HashMap::new(),last_time:0.,building:true,bench_on,bench_ring:[0.;60],bench_len:0};
 s.terrain();s.flush_static();
 s.illuminate(None);
 s.building=false;s.begin_batches();s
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
   let mesh=std::mem::replace(m,blank());
   self.static_world.push(StaticBatch::from_mesh(mesh));
  }
  self.begin_batches();
 }
 #[inline]
 fn lit_color(world_pos:Vec3,normal:Vec3,tint:Color,tone:u32,haze_on:bool)->Color{
  let ndl=normal.dot(SUN_DIR);
  let sun_lit=0.18+0.82*ndl.max(0.);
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
   quad(m,p,[Vec2::ZERO;4],c);
  }
 }
 fn soft_shadow(&mut self,pos:Vec3,rx:f32,rz:f32,alpha:f32){
  let bi=self.ensure_batch(13,36);
  let m=&mut self.batches[bi];
  let center=m.vertices.len() as u16;
  m.vertices.push(Vertex::new2(pos,Vec2::ZERO,Color::new(0.028,0.025,0.021,alpha)));
  for (cx,sz) in SHADOW_RING{
   m.vertices.push(Vertex::new2(pos+vec3(cx*rx,0.,sz*rz),Vec2::ZERO,Color::new(0.028,0.025,0.021,0.)));
  }
  for i in 0..12u16{
   let next=(i+1)%12;
   m.indices.extend_from_slice(&[center,center+1+i,center+1+next]);
  }
 }
 #[cfg(not(skinned))]
 fn ball(&mut self,o:Vec3,sz:Vec3,c:u32){self.add(BALL,o,sz,I,c)}
 fn ball_lod(&mut self,o:Vec3,sz:Vec3,c:u32){self.add(ORB_LOD,o,sz,I,c)}
 fn ball_tiny(&mut self,o:Vec3,sz:Vec3,c:u32){self.add(ORB_TINY,o,sz,I,c)}
 fn arrow_model(&mut self,tip:Vec3,direction:Vec3){
  let d=direction.normalize_or_zero();if d.length_squared()<0.5{return}
  let rotation=Quat::from_rotation_arc(Y,d);
  self.add(ARROW_SHAFT,tip-d*0.38,vec3(0.014,0.52,0.014),rotation,0x795433);
  self.add(ARROW_HEAD,tip-d*0.07,vec3(0.052,0.14,0.052),rotation,0xc7d1d4);
  self.add(ARROW_FLETCHING,tip-d*0.55,vec3(0.09,0.20,0.09),rotation,0x8b3430);
  self.add(ARROW_NOCK,tip-d*0.645,vec3(0.035,0.032,0.035),rotation,0x35271f);
 }
 pub(crate) fn rod(&mut self,a:Vec3,b:Vec3,r:f32,c:u32){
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
    m.vertices.push(vtx(vpos,vec2(sx,i as f32*0.7),c,n,6.));
   }
  }
  for i in 0..4u16{
   let r0=offset+i*3;let r1=r0+3;
   for tri in [[r0,r0+1,r1+1],[r0,r1+1,r1],[r0+1,r0+2,r1+2],[r0+1,r1+2,r1+1]]{
    m.indices.extend_from_slice(&tri);
   }
  }
 }
 fn weapon(&mut self,at:Vec3,rot:Quat,which:u8,pull:f32,scale:f32){
 let pt=|x,y,z|at+rot*vec3(x,y,z)*scale;
 if which==1{
    self.court_blade(at,rot,scale);
 }else if which==3{
     let tip=pt(0.,1.,-0.11);
     self.rod(pt(0.,-0.2,0.),pt(0.,0.34,0.),0.036*scale,TAN);
     self.rod(pt(0.,0.32,0.),tip,0.02*scale,0x4b2a25);
     self.ball_lod(pt(0.,0.15,0.),Vec3::splat(0.054*scale),GOLD);
     self.ball_lod(tip,Vec3::splat(0.03*scale),GOLD);
 }else if which==2{
    self.longbow(at,rot,pull,scale)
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
 #[cfg(any(not(skinned),test))]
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
     hero.pos=vec3(0.75,0.,-KEEP_RADIUS+7.2);
     hero.yaw=PI-0.34+0.15*(time*0.54).sin();
     hero.pitch=-0.02;
     hero.gear[0]=if mode==1{2}else{1};
     let scene=World{p:vec![hero.clone()],..Default::default()};
     self.render(&scene,&hero,3,time,68.,false,None);
 }

 pub fn render(&mut self,w:&World,me:&Hero,view:u8,time:f32,fov:f32,bob:bool,building:Option<&crate::build::Sandbox>)->Camera3D{
 let f=look(me.yaw,me.pitch);let right=forward(me.yaw+PI*0.5);
 #[cfg(not(skinned))] let up=right.cross(f);
 let sway=if bob{me.gait.sin()*(me.vel.xz().length()/5.).min(1.)}else{0.};
 let eye=me.eye();
 let mut cam=Camera3D{position:eye,target:eye+f,up:Y,fovy:fov.to_radians(),z_far:205.,z_near:0.025,..Default::default()};
 if view==3{
     let ratio=screen_width()/screen_height().max(1.);
     let arm=3.89*(1.7778/ratio).max(1.);
     let offset=-0.765;
     cam.position=me.pos+vec3(offset+0.28*(time*0.16).sin(),1.18,arm);
     cam.target=me.pos+vec3(offset,0.90,0.);
     cam.fovy=41.0f32.to_radians();
 }else if view!=0{
 let back=if view==1{-1.}else{1.};
 // Frame the character at a consistent size across vertical fields of view.
 let distance=(3.45*34f32.to_radians().tan()/(cam.fovy*0.5).tan()).clamp(1.7,5.2);
 let mut arm=f*back*distance+Y*0.68+right*0.72;
 if building.is_none()&&me.course.is_none(){
   let limit=ARENA_LIMIT+0.35;
   for j in [0,2]{if (eye[j]+arm[j]).abs()>limit{arm*=((limit*arm[j].signum()-eye[j])/arm[j]).clamp(0.07,1.)}}
 }
 if let Some(scene)=building {arm=scene.chase_arm(eye,arm);}
 cam.position=eye+arm;cam.position.y=cam.position.y.max(0.32);
 cam.target=if let Some(scene)=building{scene.aim_point(me)}else if view==1{aim_point(me)}else{eye-Y*0.38};
 }
 let dt=if self.last_time>0.{(time-self.last_time).clamp(0.0005,0.05)}else{1./60.};
 self.last_time=time;
 let visible=|p:&&Hero|p.course.is_some()==me.course.is_some() &&
     (p.id==me.id || if me.enemy==0{p.enemy==0}else{p.id==me.enemy});
 self.anims.retain(|id,_|w.get(*id).is_some());
 #[cfg(skinned)]
 self.actors.retain(w);
 self.illuminate(building.map(|_|me.build_decks.as_slice()));
 let deck=me.floor_height();
 self.shadows.begin(deck);
 self.begin_batches();
 for p in w.p.iter().filter(visible){
  let mut anim=self.anims.remove(&p.id).unwrap_or_default();
  let mut local=p.clone();
  local.pos.y-=p.floor_height();
  anim.step(&local,dt);
  anim.build=building.map(|s|(s.selected,s.hand_motion()));
  #[cfg(skinned)] self.cast_actor(p,&anim,time);
  #[cfg(not(skinned))] self.hero(p,&anim,time,p.id==me.id);
  self.anims.insert(p.id,anim);
 }
 for m in &self.batches[..self.active_batches]{if !m.indices.is_empty(){draw_mesh(m)}}
 self.shadows.end();
 self.toon.silhouettes(self.shadows.texture(),deck);
 self.sky.draw(&cam,time);
 set_camera(&cam);
 let frustum=Frustum::new(&cam);
 self.valley.draw(&cam,&frustum,building.is_some(),time,deck);
 self.toon.begin(cam.position,time,true);
 if building.is_none(){draw_mesh(&self.floor);}
 let mut static_drawn=0usize;
 for b in self.static_world.iter().filter(|_|building.is_none()){
  if !frustum.sees(b){continue}
  draw_mesh(&b.mesh);
  static_drawn+=1;
 }
 self.begin_batches();
 if building.is_none(){self.braziers(time);}
 if let Some(i)=me.course{self.trail(i,time)}
 if let Some(scene)=building{scene.render(self,me,time)}
 for p in w.p.iter().filter(visible){
  let height=p.pos.y-p.floor_height();
  if height > -0.01 && height < 1.5 {
     self.soft_shadow(vec3(p.pos.x,p.floor_height()+0.012,p.pos.z),0.5,0.38,0.48*(1.-height/1.5));
  }
  if p.id!=me.id||(view!=0&&cam.position.distance(eye)>1.05){
    #[cfg(not(skinned))] {
      let anim=self.anims[&p.id];
      self.hero(p,&anim,time,p.id==me.id);
    }
    #[cfg(skinned)] self.draw_actor(p,&self.anims[&p.id].clone(),time,cam.position);
  }
  if let Some((o,_,item,_))=p.drop{self.weapon(o+Y*(0.25+0.07*(time*3.).sin()),Quat::from_rotation_y(time),item,0.,0.55)}
 }
 for p in w.p.iter().filter(visible) {
     if let Some(hit)=p.contact {
         if p.id!=me.id||view!=0{self.contact(hit,cam.position);}
     }
 }
 for b in &w.arrows {
     let local_embedded_first_person=b.embedded.is_some()&&b.target==me.id&&view==0;
     if (b.owner==me.id||b.target==me.id)&&!local_embedded_first_person {
         self.arrow_model(b.pos,b.v)
     }
 }
 if view==0{
 // Draw the world at the selected FOV. A separate projection for the hands
 // keeps them the same on screen through a sprint or a change to wide FOV.
 for m in &self.batches[..self.active_batches]{if !m.indices.is_empty(){draw_mesh(m)}}
 self.begin_batches();
 let hands=Camera3D{position:eye,target:eye+f,up:Y,fovy:68.0f32.to_radians(),z_near:cam.z_near,z_far:cam.z_far,..Default::default()};
 set_camera(&hands);
 self.toon.begin(eye,time,true);
 // Project the hand and gear as a close foreground layer. Near scenery and
 // opponents no longer cut through the blade when the camera moves.
 let first=self.active_batches-1;
 let start=self.batches[first].vertices.len();
 let item=equipment(me);
 #[cfg(not(skinned))]
 let (anchor,r)={
 let skin=me.skin.min(3);
 let cloth=[0x2051bc,0x08744f,0x792dcc,0xc12e38][skin];
 let arm_col=[SILVER,0x3b9862,0x924ace,0xf18827][skin];
 let action=self.anims[&me.id].action;
 let turn=Quat::from_rotation_y(-me.yaw)*Quat::from_rotation_x(me.pitch);
 let pose=action.view();
 let (anchor,r)=if item==1{
  (eye+turn*(pose.hand+vec3(0.019*sway,-0.022*sway.abs()+0.004*(time*2.7).sin(),0.)),turn*pose.rotation())
 }else{
  let stroke=action.cut(me,true);
  let anchor=eye+right*(0.396+0.019*sway)+f*(0.61+me.charge*0.18+stroke.force*0.12)-up*(0.286-0.035*stroke.wind+0.028*sway.abs());
  (anchor,turn*Quat::from_rotation_z(0.285)*Quat::from_rotation_x(-0.27-stroke.force*0.82))
 };
 self.weapon(anchor,r,item,me.charge,if item==1{0.594}else{0.54});
 let elbow=eye+right*0.39-up*0.40+f*0.21;
 let wrist=elbow.lerp(anchor,0.78);
 self.rod(elbow,wrist,0.078,cloth);
 self.rod(elbow.lerp(anchor,0.54),wrist,0.081,arm_col);
 self.rod(elbow.lerp(anchor,0.70),wrist,0.083,GOLD);
 self.rod(wrist,anchor,0.059,INK);
 self.ball(anchor,Vec3::splat(0.073),if skin==0{SILVER}else{TAN});
 (anchor,r)
 };
 #[cfg(skinned)]
 let (anchor,r)=self.draw_hands(me,item,eye,time,sway,building.map(|scene|scene.hand_motion()));
 if let Some(scene)=building{scene.held(self,anchor,r);}
 for (index,batch) in self.batches[first..self.active_batches].iter_mut().enumerate(){
     let skip=if index==0{start}else{0};
     for v in &mut batch.vertices[skip..] {
         let delta=v.position-eye;
         let horizontal=delta.dot(right);
         let fit=(screen_width()/screen_height().max(1.)/1.45).min(1.);
         v.position=eye+(delta+right*horizontal*(fit-1.))*0.21;
     }
 }
 if item==3&&me.float.is_some(){
     for m in &self.batches[..self.active_batches]{if !m.indices.is_empty(){draw_mesh(m)}}
     self.begin_batches();
     set_camera(&cam);
     self.toon.begin(eye,time,true);
     let tip=anchor+r*vec3(0.,0.54,-0.0594)-eye;
     let along=f*tip.dot(f);
     let fit=(screen_width()/screen_height().max(1.)/1.45).min(1.);
     let transverse=tip-along+right*tip.dot(right)*(fit-1.);
     let projected=along+transverse*(cam.fovy*0.5).tan()/(hands.fovy*0.5).tan();
     self.line_to_float(eye+projected,me);
 }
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
 fn distant_batches_outside_the_view_are_skipped_without_clipping_edges(){
    let view=Frustum::from_view_projection(Mat4::perspective_rh_gl(90f32.to_radians(),1.,0.1,100.));
    let batch=|x,z|StaticBatch{mesh:blank(),center:vec3(x,0.,z),extent:Vec3::ONE};
    assert!(view.sees(&batch(0.,-3.)));
    assert!(view.sees(&batch(5.4,-5.)));
    assert!(view.sees(&batch(-5.4,-5.)));
    assert!(view.sees(&batch(0.,0.)));
    assert!(!view.sees(&batch(10.,-5.)));
    assert!(!view.sees(&batch(0.,3.)));
    assert!(!view.sees(&batch(0.,-120.)));
 }
 #[test]
 fn shoulder_view_converges_on_the_real_attack_ray(){
    let mut h=Hero::new(1,"Test".into(),0);
    for pitch in [-1.46,-0.5,0.,0.5,1.46]{
       h.yaw=0.43;h.pitch=pitch;
       let aim=look(h.yaw,h.pitch);
       let range=aim_point(&h)-h.eye();
       assert!((range.length()-REACH).abs()<1e-5);
       assert!(range.normalize().distance(aim)<1e-5);
    }
 }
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
