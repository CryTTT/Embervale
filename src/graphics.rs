use macroquad::prelude::*;
use crate::game::*;
use std::collections::HashMap;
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
const BALL:usize=0;const CAP:usize=1;const RING:usize=2;const HELM:usize=3;const TUNIC:usize=4;const TOWER:usize=5;const ROOF:usize=6;const HAT:usize=7;const TREE:usize=8;const BLADE:usize=9;const COLUMN:usize=10;const GEM:usize=11;const PAULDRON:usize=12;const EAR:usize=13;const HOOD:usize=14;const SHIELD:usize=15;const QUIVER:usize=16;
const GOLD:u32=0xffbf38;const SILVER:u32=0xc5ddfc;const INK:u32=0x201a37;const TAN:u32=0x975536;const SNOW:u32=0xfff1c7;
const I:Quat=Quat::IDENTITY;
const Y:Vec3=Vec3::Y;
#[derive(Clone,Copy,Default)]
struct AnimState{
 prev_pos:Vec3,
 prev_vy:f32,
 prev_yaw:f32,
 yaw_vel:f32,
 land_squash:f32,
 land_vel:f32,
 stride_phase:f32,
 cape_lag:Vec2,
 air_blend:f32,
 init:bool,
}
impl AnimState{
 fn step(&mut self,p:&Hero,dt:f32){
  if !self.init{
   self.prev_pos=p.pos;self.prev_vy=p.vel.y;self.prev_yaw=p.yaw;
   self.stride_phase=p.gait;self.init=true;return;
  }
  let dyaw=(p.yaw-self.prev_yaw).sin().atan2((p.yaw-self.prev_yaw).cos());
  let raw_yaw_vel=(dyaw/dt).clamp(-10.,10.);
  self.yaw_vel+=(raw_yaw_vel-self.yaw_vel)*(1.-(-12.*dt).exp());

  let grounded=p.pos.y<=0.035;
  let was_air=self.prev_pos.y>0.035||self.prev_vy< -1.2;
  if grounded&&was_air&&self.prev_vy< -0.8{
   let impact=(-self.prev_vy).clamp(1.5,14.)*0.042;
   self.land_vel+=impact*14.;
  }
  let acc=-150.*self.land_squash-19.*self.land_vel;
  self.land_vel+=acc*dt;
  self.land_squash=(self.land_squash+self.land_vel*dt).clamp(-0.04,0.22);

  let target_air=if grounded{0.}else{1.};
  self.air_blend+=(target_air-self.air_blend)*(1.-(-14.*dt).exp());

  let horiz_speed=p.vel.xz().length();
  let ground_factor=1.-self.air_blend*0.85;
  if horiz_speed>0.06{
   self.stride_phase=(self.stride_phase+horiz_speed*4.2*dt*ground_factor).rem_euclid(TAU);
  }else{
   let nearest=if self.stride_phase<PI{0.}else{TAU};
   self.stride_phase+=(nearest-self.stride_phase)*(1.-(-8.*dt).exp());
  }

  let r=Quat::from_rotation_y(-p.yaw);
  let local_v=(r.inverse()*vec3(p.vel.x,0.,p.vel.z)).xz();
  let target_lag=vec2(local_v.x*0.045+self.yaw_vel*0.025,local_v.y*0.055);
  self.cape_lag+=(target_lag-self.cape_lag)*(1.-(-9.*dt).exp());

  self.prev_pos=p.pos;self.prev_vy=p.vel.y;self.prev_yaw=p.yaw;
 }
}
pub struct Graphics{parts:Vec<Shape>,batches:Vec<Mesh>,static_world:Vec<Mesh>,sky:Mesh,floor:Mesh,anims:HashMap<u32,AnimState>,last_time:f32}
fn blank()->Mesh{Mesh{vertices:vec![],indices:vec![],texture:None}}
fn quad(m:&mut Mesh,p:[Vec3;4],uv:[Vec2;4],c:Color){
 let start=m.vertices.len() as u16;
 for j in 0..4{m.vertices.push(Vertex::new2(p[j],uv[j],c))}
 for v in [0,1,2,0,2,3]{m.indices.push(start+v)}
}
impl Graphics{
 pub fn new(bg:Texture2D,ground:Texture2D)->Self{
 macro_rules! part{($n:literal)=>{parse(include_str!(concat!("../models/",$n,".obj")))}}
 let parts=vec![part!("orb"),part!("cap"),part!("ring"),part!("helm"),part!("tunic"),part!("tower"),part!("roof"),part!("hat"),part!("pine"),part!("blade"),part!("column"),part!("gem"),part!("pauldron"),part!("ear"),part!("hood"),part!("shield"),part!("quiver")];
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
 let mut s=Self{parts,batches:vec![],static_world:vec![],sky,floor,anims:HashMap::new(),last_time:0.};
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
 fn cape(&mut self,rows:[(Vec3,Quat,f32);5],tone:u32){
  if self.batches.last().map_or(true,|m|m.indices.len()+48>4600){self.batches.push(blank())}
  let m=self.batches.last_mut().unwrap();
  let offset=m.vertices.len() as u16;
  let sun=vec3(-0.47,0.82,-0.33);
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
    let lum=0.75+0.37*n.dot(sun).max(-0.58)+0.12*n.y;
    let vpos=pos+rot*vec3(sx,0.,dz);
    m.vertices.push(Vertex::new2(vpos,Vec2::ZERO,shade(tint,lum)));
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
 if pull>0.{
  let pt_arrow=pt(0.,0.,-0.48+pull*0.4);
  let tip_arrow=pt(0.,0.,0.27+pull*0.44);
  self.rod(pt_arrow,tip_arrow,0.015*scale,TAN);
  self.add(GEM,pt_arrow,Vec3::splat(0.032*scale),rot*Quat::from_rotation_x(PI*0.5),SILVER);
  self.ball(tip_arrow,Vec3::splat(0.036*scale),0xf32641);
 }
 }
 }
 fn shield(&mut self,at:Vec3,rot:Quat,cloth:u32,scale:f32){
  let s=Vec3::splat(scale);
  self.add(SHIELD,at+rot*vec3(0.,-0.25*scale,0.),vec3(0.32,0.52,0.32)*s,rot,cloth);
  self.add(SHIELD,at+rot*vec3(0.,-0.22*scale,0.01*scale),vec3(0.35,0.46,0.28)*s,rot,GOLD);
  self.ball(at+rot*vec3(0.,-0.02*scale,-0.045*scale),Vec3::splat(0.068*scale),GOLD);
  self.ball(at+rot*vec3(0.,-0.02*scale,-0.072*scale),Vec3::splat(0.036*scale),0x0e9df4);
 }
 fn hero(&mut self,p:&Hero,anim:&AnimState,t:f32,own:bool){
  let r=Quat::from_rotation_y(-p.yaw);
  let horiz_speed=p.vel.xz().length();
  let move_blend=(horiz_speed/0.45).clamp(0.,1.);
  let run_blend=((horiz_speed-3.5)/2.2).clamp(0.,1.);
  let ground_blend=1.-anim.air_blend;
  let local_v=(r.inverse()*vec3(p.vel.x,0.,p.vel.z)).xz();
  let move_dir=if horiz_speed>0.08{local_v/horiz_speed}else{vec2(0.,-1.)};

  // Natural idle breathing (phased per character) & subtle weight shift
  let breath_phase=t*2.35+(p.id as f32*1.73);
  let breath=breath_phase.sin();
  let idle_sway=(t*1.05+(p.id as f32*2.17)).sin()*0.012*(1.-move_blend)*ground_blend;

  // Double-bounce locomotion rise + breathing + landing squash
  let double_bounce=(anim.stride_phase*2.).cos().abs();
  let stride_bob=(0.018+0.024*run_blend)*double_bounce*move_blend*ground_blend;
  let jump_tuck=if anim.air_blend>0.01{0.03*anim.air_blend*(p.vel.y.clamp(-8.,8.)/8.)}else{0.};
  let rise=stride_bob+0.012*breath*(1.-0.5*move_blend)+jump_tuck-anim.land_squash-p.low;

  // Torso lean (forward into sprint, lateral bank on strafe/turn) & counter-rotation
  let fwd_lean=(0.05+0.15*run_blend)*move_blend*(-move_dir.y)*ground_blend+anim.land_squash*0.55;
  let side_bank=(-move_dir.x*0.07*move_blend+anim.yaw_vel*0.022).clamp(-0.18,0.18);
  let stride_cos=anim.stride_phase.cos();
  let torso_twist=-stride_cos*(0.09+0.07*run_blend)*move_blend*ground_blend;
  let torso_rot=r*Quat::from_rotation_y(torso_twist)*Quat::from_rotation_x(-fwd_lean)*Quat::from_rotation_z(-side_bank);

  let o=|x:f32,y:f32,z:f32|p.pos+r*vec3(x+idle_sway,y+rise,z);
  let t_pt=|x:f32,y:f32,z:f32|p.pos+r*vec3(idle_sway,0.62+rise,0.)+torso_rot*vec3(x,y-0.62,z);

  let skin=p.skin.min(3);
  let cloth=if p.flash>0.33{0xfa493a}else{[0x2051bc,0x08744f,0x792dcc,0xc12e38][skin]};
  let body=[SILVER,0x3b9862,0x924ace,0xf18827][skin];
  let swing=(PI*(p.attack/0.22)).sin();
  let mut hand=Vec3::ZERO;

  // Exact foot-sliding-free stride: stride_half = 0.374m matches 4.2 rad/s per m/s
  let stride_half=0.374;
  let air_vy=(p.vel.y/9.).clamp(-1.,1.);

  for side in [-1.,1.]{
   let phase=(anim.stride_phase+if side>0.{0.}else{PI}).rem_euclid(TAU);
   let (sweep,lift)=if phase<PI{
    (-phase.cos(),phase.sin().powf(0.85)*(0.125+0.105*run_blend))
   }else{
    let u=(phase-PI)/PI;
    (1.-2.*u,0.)
   };

   let ground_foot=vec3(
    0.135*side+idle_sway*0.3+move_dir.x*stride_half*sweep*move_blend,
    0.105+lift*move_blend,
    move_dir.y*stride_half*sweep*move_blend
   );
   let air_foot=vec3(
    0.145*side,
    0.105+if side>0.{0.16*air_vy.max(0.)+0.04}else{0.06}+(-air_vy).max(0.)*0.03,
    if side>0.{-0.14*air_vy.max(0.)}else{0.18}
   );
   let local_foot=ground_foot.lerp(air_foot,anim.air_blend);
   let foot=p.pos+r*local_foot;

   let hip=o(0.13*side,0.62,0.);
   let knee_bend=0.09+0.08*lift*move_blend+anim.land_squash*0.55+anim.air_blend*(if side>0.{0.14}else{0.05});
   let knee=(foot+hip)*0.5+r*vec3(0.015*side*anim.land_squash,0.02*anim.land_squash,-knee_bend);
   let leg_col=if skin==0{0x3c4d6d}else if skin==2{0x2b1d47}else{INK};
   let shin_col=if skin==0{SILVER}else{TAN};
   self.rod(hip,knee,0.11,leg_col);self.rod(knee,foot,0.109,shin_col);
   self.ball(knee,vec3(0.116,0.122,0.118),body);
   let boot_col=if skin==0{0x384664}else if skin==2{0x44226e}else{0x5c342b};
   let foot_pitch=if phase<PI&&anim.air_blend<0.5{phase.sin()*0.25*move_blend}else{0.};
   let foot_rot=r*Quat::from_rotation_x(foot_pitch);
   self.add(CAP,foot+r*vec3(0.,0.06,0.),vec3(0.122,0.085,0.122),r,if skin==0{GOLD}else{0x734028});
   self.add(BALL,foot+r*vec3(0.,0.,-0.065),vec3(0.138,0.12,0.215),foot_rot,boot_col);

   // Contralateral arm swing: left arm swings opposite to left leg
   let arm_phase=(anim.stride_phase+if side>0.{PI}else{0.}).rem_euclid(TAU);
   let arm_arc=arm_phase.cos()*move_blend;
   let shoulder=t_pt(side*0.304,1.105+0.012*breath,0.);
   let wrist=if side>0.&&p.weapon()!=0{
    if p.blocking{
     t_pt(0.18,0.96,-0.32)
    }else if p.charge>0.{
     t_pt(0.32,0.98,-0.30-p.charge*0.22)
    }else if p.attack>0.{
     t_pt(0.405-swing*0.36,0.87+swing*0.35,-0.32-swing*0.48)
    }else{
     t_pt(0.39,0.83+0.02*breath+0.05*arm_arc*ground_blend,-0.28+0.09*arm_arc*ground_blend)
    }
   }else if side<0.&&p.blocking&&p.weapon()==1{
    t_pt(-0.18,0.98,-0.34)
   }else{
    let air_arm_y=0.14*anim.air_blend;
    let air_arm_x=0.08*anim.air_blend;
    t_pt(
     side*(0.37+air_arm_x),
     0.72+0.014*breath+0.05*arm_arc.max(0.)*ground_blend+air_arm_y,
     -0.11+0.20*arm_arc*ground_blend*(1.+0.35*run_blend)
    )
   };
   let elbow_back=0.085+0.06*run_blend*move_blend;
   let elbow=(shoulder+wrist)*0.5+torso_rot*vec3(side*0.075,-0.04,elbow_back);
   self.rod(shoulder,elbow,0.10,cloth);self.rod(elbow,wrist,0.09,body);
   // Layered shoulder pauldron/mantle per hero
   let pauldron_col=match skin{0=>SILVER,1=>0x1d7042,2=>0x4a1d8c,_=>0xd94338};
   let pauldron_rot=torso_rot*Quat::from_rotation_z(-side*0.32);
   self.add(PAULDRON,shoulder+torso_rot*vec3(side*0.03,-0.06,0.),vec3(0.19,0.20,0.20),pauldron_rot,pauldron_col);
   if skin==0||skin==2{
    self.add(RING,shoulder+torso_rot*vec3(side*0.03,-0.02,0.),vec3(0.165,0.22,0.165),pauldron_rot,GOLD);
   }
   // Wrist gauntlet/cuff & hand
   let cuff_pos=elbow.lerp(wrist,0.72);
   self.add(CAP,cuff_pos,vec3(0.105,0.085,0.105),Quat::from_rotation_arc(Y,(wrist-elbow).normalize_or_zero()),if skin==0{GOLD}else{TAN});
   self.ball(wrist,Vec3::splat(0.115),if skin==0{SILVER}else if skin==3{SNOW}else{TAN});
   if side<0.&&p.blocking&&p.weapon()==1{
    self.shield(wrist+torso_rot*vec3(-0.04,0.04,-0.08),torso_rot*Quat::from_rotation_y(0.25),cloth,1.0);
   }
   if side>0.{hand=wrist}
  }

  // Torso with subtle breathing expansion, belt, buckle & side pouches
  let chest_scale=1.+0.018*breath;
  self.add(TUNIC,t_pt(0.,0.51,0.),vec3(0.325*chest_scale,0.73,0.237*chest_scale),torso_rot,cloth);
  if skin==0{
   // Sun Knight chestplate & gold trim
   self.add(PAULDRON,t_pt(0.,0.86,-0.03),vec3(0.31*chest_scale,0.34,0.24*chest_scale),torso_rot*Quat::from_rotation_x(0.08),SILVER);
   self.ball(t_pt(0.,1.02,-0.22),Vec3::splat(0.055),GOLD);
  }else if skin==1{
   // Wildwood Ranger leather quiver & arrows on back
   let q_rot=torso_rot*Quat::from_rotation_z(-0.42)*Quat::from_rotation_x(0.22);
   self.add(QUIVER,t_pt(-0.06,0.82,0.22),vec3(0.095,0.44,0.095),q_rot,TAN);
   for f in [-0.03,0.,0.03]{
    let tip=t_pt(-0.06,0.82,0.22)+q_rot*vec3(f,0.52,0.);
    self.rod(t_pt(-0.06,0.82,0.22)+q_rot*vec3(f,0.36,0.),tip,0.014,SNOW);
    self.ball(tip,Vec3::splat(0.032),0xf89e31);
   }
  }else if skin==2{
   // Star Mage celestial chest amulet
   self.add(GEM,t_pt(0.,1.04,-0.225),vec3(0.065,0.11,0.045),torso_rot,0x47eaff);
  }else if skin==3{
   // Fox Scout cream fur chest ruff
   self.add(PAULDRON,t_pt(0.,0.95,-0.04),vec3(0.27*chest_scale,0.24,0.23*chest_scale),torso_rot,SNOW);
  }
  self.add(CAP,t_pt(0.,0.805,0.),vec3(0.272*chest_scale,0.115,0.224*chest_scale),torso_rot,if skin==2{0x361568}else{TAN});
  self.add(GEM,t_pt(0.,0.804,-0.225),vec3(0.072,0.072,0.045),torso_rot,GOLD);
  for side in [-1.,1.]{
   self.ball(t_pt(side*0.255,0.77,0.02),vec3(0.07,0.085,0.095),if skin==0{0x5c342b}else{0x734028});
  }

  // Smooth procedural 5-row flowing cape with inertia, wind wave, and vertical billow
  let cape_anchor=t_pt(0.,1.12,0.19);
  let billow=(-p.vel.y*0.055).clamp(-0.2,0.52)+anim.land_squash*0.75;
  let base_flare=0.18+move_blend*(0.24+0.32*run_blend)+billow+anim.cape_lag.y*0.45;
  let mut cape_pos=cape_anchor;
  let mut cape_rows=[(cape_anchor,torso_rot,0.22);5];
  let mut clasp_pos=cape_anchor+torso_rot*vec3(0.,-0.22,0.06);
  let mut clasp_rot=torso_rot;
  for seg in 0..5{
   let u=seg as f32;
   let wave=(t*(4.2+4.8*run_blend)-u*1.05+p.id as f32*0.9).sin()*(0.035+0.085*move_blend+0.05*anim.air_blend);
   let sway_x=anim.cape_lag.x*(0.35+0.3*u)+(t*3.1-u*0.8).cos()*0.018*(1.+move_blend);
   let pitch=-(base_flare*(0.55+0.14*u)+wave).clamp(-0.15,1.18);
   let seg_rot=torso_rot*Quat::from_rotation_x(pitch)*Quat::from_rotation_z(sway_x);
   cape_rows[seg]=(cape_pos,seg_rot,0.20+0.032*u);
   if seg==1{clasp_pos=cape_pos+seg_rot*vec3(0.,-0.02,0.055);clasp_rot=seg_rot}
   cape_pos+=seg_rot*vec3(0.,-0.165,0.);
  }
  self.cape(cape_rows,cloth);
  self.add(GEM,clasp_pos,vec3(0.092,0.20,0.05),clasp_rot,if skin==2{0x47eaff}else{GOLD});

  self.add(RING,t_pt(0.,1.224,0.),vec3(0.286,0.79,0.244),torso_rot,if skin==0{GOLD}else{cloth});
  self.ball(t_pt(0.,1.18,-0.256),Vec3::splat(0.069),GOLD);

  let head_rot=r*Quat::from_rotation_y(torso_twist*0.35)*Quat::from_rotation_x(p.pitch*0.63-fwd_lean*0.35);
  let head=|x:f32,y:f32,z:f32|t_pt(0.,1.54,0.)+head_rot*vec3(x,y,z);
  self.add(HELM,head(0.,-0.258,0.),vec3(0.346,0.598,0.334),head_rot,body);
  self.add(BALL,head(0.,-0.042,-0.208),vec3(0.293,0.206,0.174),head_rot,[0x12142a,0xb76843,0x16102d,0xffe2bb][skin]);
  for k in [-1.,1.]{
   self.add(BALL,head(k*0.105,-0.04,-0.373),vec3(0.031,0.074,0.015),head_rot,[0x43eaff,0xffdb61,0x65ffdc,INK][skin]);
   if skin==3{
    // Sculpted rounded fox ears with cream inner ear
    let ear_rot=head_rot*Quat::from_rotation_z(-k*0.36)*Quat::from_rotation_x(0.12);
    self.add(EAR,head(0.21*k,0.14,0.02),vec3(0.22,0.34,0.22),ear_rot,body);
    self.add(EAR,head(0.21*k,0.135,-0.015),vec3(0.13,0.23,0.12),ear_rot,SNOW);
   }else if skin==1{
    // Elfin ears under the hood
    let ear_rot=head_rot*Quat::from_rotation_z(-k*0.85)*Quat::from_rotation_y(k*0.2);
    self.add(EAR,head(0.29*k,-0.02,-0.04),vec3(0.12,0.22,0.12),ear_rot,0xd48e66);
   }
  }
  if skin==0{
   // Sun Knight visor brow, golden diadem, sun gem, and flowing crest plume
   self.add(RING,head(0.,0.08,-0.02),vec3(0.358,0.42,0.366),head_rot*Quat::from_rotation_x(0.08),GOLD);
   self.add(GEM,head(0.,0.12,-0.36),vec3(0.068,0.10,0.045),head_rot,0x43eaff);
   for j in 0..6{
    let u=j as f32*0.078;
    let plume_wave=(t*(5.2+4.5*run_blend)-j as f32*0.95+p.id as f32).sin()*(0.012+0.032*move_blend+0.02*anim.air_blend);
    let plume_dip=-anim.land_squash*0.25*(j as f32/5.)+(p.vel.y*-0.008).clamp(-0.04,0.06)*(j as f32/5.);
    let plume_x=plume_wave+anim.cape_lag.x*0.18*(j as f32/5.);
    let plume_z=u*(1.+0.35*move_blend);
    let plume_y=0.355+u*(0.57-1.8*u)+plume_dip;
    let sz=1.-j as f32*0.06;
    self.add(BALL,head(plume_x,plume_y,plume_z),vec3(0.072*sz,0.128*sz,0.142*sz),head_rot*Quat::from_rotation_z(-plume_x*2.2),0xf32641)
   }
  }
  if skin==1{
   // Wildwood Ranger sculpted forest hood & golden feather
   self.add(HOOD,head(0.,-0.11,0.06),vec3(0.45,0.58,0.47),head_rot*Quat::from_rotation_x(-0.08),0x0a6642);
   self.add(EAR,head(0.24,0.22,0.05),vec3(0.075,0.26,0.075),head_rot*Quat::from_rotation_z(-0.45)*Quat::from_rotation_x(-0.2),0xf89e31);
  }
  if skin==2{
   // Star Mage curled wizard hat with gold hatband and cyan star gem
   let hat_tilt=Quat::from_rotation_z(-0.08+anim.cape_lag.x*0.25)*Quat::from_rotation_x(anim.land_squash*0.5-move_blend*0.08);
   let hat_rot=head_rot*hat_tilt;
   self.add(HAT,head(0.,0.095,0.),vec3(0.68,0.68,0.68),hat_rot,cloth);
   self.add(RING,head(0.,0.18,0.),vec3(0.36,0.34,0.36),hat_rot,GOLD);
   self.add(GEM,head(0.,0.22,-0.34),vec3(0.075,0.14,0.065),hat_rot,0x47eaff);
  }
  if skin==3{
   // Fox Scout snout + nose + dynamic bushy tail with white tip
   self.add(BALL,head(0.,-0.085,-0.33),vec3(0.095,0.072,0.11),head_rot,SNOW);
   self.ball(head(0.,-0.092,-0.415),Vec3::splat(0.042),INK);
   for j in 0..6{
    let u=j as f32*0.12;
    let tail_wave=(t*(3.6+4.*run_blend)-j as f32*0.85+p.id as f32).sin()*(0.11+0.08*move_blend);
    let tail_x=tail_wave+anim.cape_lag.x*0.35*(j as f32/5.);
    let tail_y=0.56+u*u*(1.-0.35*move_blend)-anim.land_squash*0.2;
    let tail_z=0.25+u*(1.+0.4*move_blend);
    self.ball(t_pt(tail_x,tail_y,tail_z),Vec3::splat(0.137*(1.-j as f32*0.05)),if j>3{SNOW}else{body})
   }
  }
  let tilt=if p.blocking{1.1}else{0.17+swing*1.25};
  self.weapon(hand,torso_rot*Quat::from_rotation_z(if p.blocking{0.9}else{-0.15})*Quat::from_rotation_x(-tilt),p.weapon(),p.charge,0.87);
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
 let dt=if self.last_time>0.{(time-self.last_time).clamp(0.0005,0.05)}else{1./60.};
 self.last_time=time;
 self.anims.retain(|id,_|w.p.iter().any(|p|p.id==*id));
 for p in &w.p{
  if p.id!=me.id&&if me.enemy==0{p.enemy!=0}else{p.id!=me.enemy}{continue}
  let mut anim=self.anims.remove(&p.id).unwrap_or_default();
  anim.step(p,dt);
  let shadow_scale=(1.-p.pos.y*0.14).clamp(0.45,1.);
  let shadow=vec3(p.pos.x,0.012,p.pos.z);
  self.add(BALL,shadow,vec3(0.48*shadow_scale,0.008,0.35*shadow_scale),I,0x8f6747);
  if p.id!=me.id||(view!=0&&cam.position.distance(eye)>1.05){self.hero(p,&anim,time,p.id==me.id)}
  self.anims.insert(p.id,anim);
  if let Some((o,_,item,_))=p.drop{self.weapon(o+Y*(0.25+0.07*(time*3.).sin()),Quat::from_rotation_y(time),item,0.,0.55)}
 }
 for b in &w.arrows{if b.owner==me.id||b.target==me.id{
 let d=b.v.normalize_or_zero();self.rod(b.pos,b.pos-d*0.66,0.022,TAN);self.ball(b.pos,Vec3::splat(0.052),SILVER);
 self.ball(b.pos-d*0.62,Vec3::splat(0.055),SNOW)
 }}
 if view==0&&me.enemy!=0{
 let skin=me.skin.min(3);
 let cloth=[0x2051bc,0x08744f,0x792dcc,0xc12e38][skin];
 let arm_col=[SILVER,0x3b9862,0x924ace,0xf18827][skin];
 let swing=(me.attack/0.22*PI).sin();let tilt=if me.blocking{1.12}else{0.21+swing*1.23};
 let anchor=eye+right*(0.445-swing*0.34)+f*(0.61+me.charge*0.18)-up*(0.293-0.08*swing+0.012*sway);
 let turn=Quat::from_rotation_y(-me.yaw)*Quat::from_rotation_x(me.pitch);
 let r=turn*Quat::from_rotation_z(if me.blocking{1.05}else{0.25})*Quat::from_rotation_x(-tilt);
 self.weapon(anchor,r,me.weapon(),me.charge,0.54);
 self.rod(eye+right*0.26-up*0.36+f*0.14,anchor,0.086,arm_col);self.ball(anchor,Vec3::splat(0.081),if skin==0{SILVER}else{TAN});
 if me.blocking&&me.weapon()==1{
  let s_pos=eye-right*0.32+f*0.56-up*0.14;
  self.shield(s_pos,turn*Quat::from_rotation_y(0.28)*Quat::from_rotation_x(-0.1),cloth,0.68);
 }
 }
 for m in &self.batches{draw_mesh(m)}
 set_default_camera();cam
 }
}
