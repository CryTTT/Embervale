use macroquad::prelude::*;
mod bot;
mod events;
pub use events::{Contact,Kind,Score};
use events::Knock;
pub use bot::Difficulty;
// One source of truth for movement, projectiles, dropped items and the camera.
pub const ARENA_LIMIT:f32=21.7;
pub const KEEP_RADIUS:f32=ARENA_LIMIT+2.1;
use serde::{Serialize,Deserialize};
pub const MODES:[&str;3]=["Classic Duel","Bow Duel","Sword Duel"];
const MAX_HEROES:usize=32;
// World units are metres. Keep physics at 120 Hz and smooth independently of render rate.
const INPUT_SCALE:f32=0.98;
const GROUND_ACCEL:f32=0.1;
const GROUND_DRAG:f32=0.546;
const AIR_DRAG:f32=0.91;
pub const PITCH_LIMIT:f32=std::f32::consts::FRAC_PI_2-0.002;
const WALK:f32=GROUND_ACCEL*INPUT_SCALE/((1.-GROUND_DRAG)*COMBAT_TICK);
const SPRINT:f32=1.3*WALK;
pub const REACH:f32=3.0;
pub const PLAYER_HALF_WIDTH:f32=0.3;
pub const PLAYER_HEIGHT:f32=1.8;
const COMBAT_TICK:f32=1./20.;
const LOW_IMPULSE:f32=0.17/COMBAT_TICK;
#[derive(Clone,Copy,Default,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub enum Launch {
    Low,
    #[default]
    Classic,
}
impl Launch {
    fn vertical(self, incoming:f32, grounded:bool, sprint:bool)->f32 {
        match self {
            // A single shallow hop, no sprint lift or upward relaunch during a combo.
            Launch::Low if grounded => LOW_IMPULSE,
            Launch::Low => incoming.min(LOW_IMPULSE),
            Launch::Classic => (incoming*0.5+0.4/COMBAT_TICK).min(0.4/COMBAT_TICK)
                + if sprint {0.1/COMBAT_TICK}else{0.},
        }
    }
}
const ARROW_SPEED:f32=3./COMBAT_TICK;
const DAMAGE_WINDOW:f32=0.5;
const SWORD_DAMAGE:i32=6;
const BOW_DAMAGE:f32=10.;
const RECOVERY_INTERVAL:f32=4.;
pub const STEP:f32=1.0/120.;
pub fn forward(y:f32)->Vec3{vec3(y.sin(),0.,-y.cos())}
pub fn look(y:f32,p:f32)->Vec3{forward(y)*p.cos()+Vec3::Y*p.sin()}
#[derive(Clone,Copy,Serialize,Deserialize,Default,Debug)]
pub struct Input{pub x:f32,pub z:f32,pub yaw:f32,pub pitch:f32,pub sprint:bool,#[serde(default)]pub tapped:bool,pub shift:bool,pub jump:bool,pub attack:bool,pub hold:bool,pub slot:usize,pub drop:bool}
#[derive(Clone,Serialize,Deserialize,Debug)]
pub struct Hero{
 pub id:u32,pub name:String,pub skin:usize,pub pos:Vec3,pub vel:Vec3,pub kb:Vec3,pub yaw:f32,pub pitch:f32,pub hp:i32,pub gait:f32,pub attack:f32,pub flash:f32,pub charge:f32,pub blocking:bool,pub running:bool,pub spent:bool,pub low:f32,pub slot:usize,pub gear:[u8;9],pub input:Input,pub drop:Option<(Vec3,usize,u8,f32)>,pub crit:bool,
 pub enemy:u32,pub mode:usize,pub elapsed:f32,pub queue:bool,pub invite:u32,pub invite_t:f32,pub imode:usize,pub result:i8,pub bot:bool,
 #[serde(default)] pub level:Difficulty,
 #[serde(default)] pub windup:f32,
 #[serde(skip)] brain:Option<Box<bot::Brain>>,
 #[serde(skip)] pub(crate) jump_pending:bool,
 #[serde(skip)] pub(crate) buffer_jump:f32,
 #[serde(skip)] pub(crate) trail_best:usize,
 #[serde(skip)] pub(crate) build_mode:bool,
 #[serde(skip)] pub(crate) build_decks:Vec<crate::platforms::Deck>,
 #[serde(default)] pub airborne_motion:bool,
 #[serde(default)] pub takeoff:f32,
 #[serde(default)] pub fall_step:f32,
 #[serde(default)] pub sprint_delay:f32,
 #[serde(default)] pub rematch:bool,
 #[serde(skip)] last_damage:i32,
 #[serde(skip)] recovery:f32,
 #[serde(default)] pub waiting:bool,
 #[serde(default)] pub course:Option<usize>,
 #[serde(default)] pub checkpoint:usize,
 #[serde(default)] pub respawns:u32,
 #[serde(default)] pub float:Option<(Vec3,Vec3)>,
 #[serde(skip)] cast:bool,
 #[serde(skip)] strike:Option<Input>,
 #[serde(default)] pub impact_time:f32,
 #[serde(default)] pub impact_ground:bool,
 #[serde(default)] pub combo:u16,
 #[serde(default)] pub combo_time:f32,
 #[serde(default)] pub contact:Option<Contact>,
 #[serde(default)] pub score:Score
}
impl Hero{
 pub fn new(id:u32,name:String,skin:usize)->Self{
 let a=id as f32*2.4;
 Self{id,name,skin:skin%3,pos:forward(a)*3.8,vel:Vec3::ZERO,kb:Vec3::ZERO,yaw:a+std::f32::consts::PI,pitch:-0.06,hp:100,gait:0.,attack:0.,flash:0.,charge:0.,blocking:false,running:false,spent:false,low:0.,slot:0,gear:[0;9],input:Input{yaw:a+std::f32::consts::PI,..Default::default()},drop:None,crit:false,enemy:0,mode:0,elapsed:0.,queue:false,invite:0,invite_t:0.,imode:0,result:0,bot:false,level:Difficulty::default(),windup:0.,brain:None,jump_pending:false,buffer_jump:0.,trail_best:0,build_mode:false,build_decks:Vec::new(),airborne_motion:false,takeoff:0.,fall_step:0.,sprint_delay:0.,rematch:false,last_damage:0,recovery:RECOVERY_INTERVAL,waiting:false,course:None,checkpoint:0,respawns:0,float:None,cast:false,strike:None,impact_time:0.,impact_ground:false,combo:0,combo_time:0.,contact:None,score:Score::default()}
 }
 pub fn reset(&mut self){*self=Self::new(self.id,self.name.clone(),self.skin)}
 fn limit_build_radius(&mut self) {
     let radial = self.pos.xz();
     let distance = radial.length();
     let limit = crate::build::WORLD_RADIUS - PLAYER_HALF_WIDTH;
     if distance <= limit {
         return;
     }
     let normal = radial / distance.max(1e-6);
     let clipped = normal * limit;
     self.pos.x = clipped.x;
     self.pos.z = clipped.y;
     for vector in [&mut self.vel, &mut self.kb] {
         let outward = vector.x * normal.x + vector.z * normal.y;
         if outward > 0. {
             vector.x -= normal.x * outward;
             vector.z -= normal.y * outward;
         }
     }
 }
 // The crouch animation lowers the hips more than the eyes. It doesn't
 // shrink the classic standing selection box.
 pub fn eye(&self)->Vec3{self.pos+Vec3::Y*(1.62-self.low/3.)}
 pub fn weapon(&self)->u8{self.gear[self.slot]}
 pub fn walk(&mut self,dt:f32){
 let c=self.input;self.yaw=c.yaw;self.pitch=c.pitch;
 let grounded=if self.course.is_some(){self.on_course_ground(self.course.unwrap())}
 else if self.build_mode {
     self.pos.y<=crate::build::terrain_height(self.pos.xz())+0.001
         || self.build_decks.iter().any(|d|d.supports(self.pos))
 }
 else {self.pos.y<=0.001};
 // Holding the physical sprint key requests sprint again on the next
 // 20 Hz tick. Double-forward is a single edge, consumed even on a miss.
 self.sprint_delay=(self.sprint_delay-dt).max(0.);
 self.input.tapped=false;
 if c.z<0.8||c.shift||self.blocking||self.charge>0.{
     self.running=false;self.spent=false;self.sprint_delay=0.;
 }else if (c.sprint&&self.sprint_delay<1e-6)||(c.tapped&&!self.spent&&grounded){
     self.running=true;self.spent=false;
 }
 self.low+=((if c.shift{0.24}else{0.})-self.low)*(1.-(-18.*dt).exp());
 // Treat a 20 Hz movement step as accelerate, travel, then retain a
 // fraction of the velocity. Interpolate that recurrence analytically so
 // quick taps and reversals respond even between two simulation ticks.
 let jump=std::mem::take(&mut self.jump_pending)||c.jump;
 self.buffer_jump=(self.buffer_jump-dt).max(0.);
 if self.course.is_some() && jump && !grounded && self.vel.y<=0. {self.buffer_jump=0.065;}
 let jumping=grounded&&(jump||self.buffer_jump>0.)&&self.impact_time==0.;
 if jumping{
     self.buffer_jump=0.;
     self.vel.y=0.42/COMBAT_TICK;
     self.takeoff=COMBAT_TICK;
     self.fall_step=COMBAT_TICK;
 }
 let airborne=!grounded && self.takeoff<=0.00001;
 self.takeoff=(self.takeoff-dt).max(0.);
 let drag=if airborne{AIR_DRAG}else{GROUND_DRAG};
 let old_drag=if self.airborne_motion{AIR_DRAG}else{GROUND_DRAG};
 self.airborne_motion=airborne;
 let speed=if self.running{SPRINT}else{WALK};
 let speed=if airborne {speed*(0.02*INPUT_SCALE/(1.-AIR_DRAG)/COMBAT_TICK/WALK)}else{speed};
 let factor=if self.blocking||self.charge>0.{0.2}else{1.}
     * if c.shift{0.3}else{1.};
 let forward=forward(c.yaw).xz();
 let right=vec2(-forward.y,forward.x);
 // Apply sneak and use-item reductions to each input BEFORE limiting the
 // vector. Full keys move at 0.98, while a diagonal reaches the unit cap.
 let axes=vec2(c.x,c.z)*(INPUT_SCALE*factor);
 let scaled=axes.clamp_length_max(1.);
 let want=(forward*scaled.y+right*scaled.x)*(speed/INPUT_SCALE);
 let boost=if jumping&&self.running {forward*(0.2/COMBAT_TICK)}else{Vec2::ZERO};
 let v=(self.vel.xz()*old_drag+boost)/drag;
 let fraction=dt/COMBAT_TICK;
 let retain=drag.powf(fraction);
 let mut next=want+(v-want)*retain;
 let travel=want*dt+(v-want)*(COMBAT_TICK*drag*(1.-retain)/(1.-drag));
 for axis in 0..2 {
    if want[axis].abs()<1e-6 && (next[axis]*drag*COMBAT_TICK).abs()<0.005{next[axis]=0.;}
 }
 self.vel.x=next.x;self.vel.z=next.y;
 let before=self.pos;
 self.pos+=travel.extend(0.).xzy();
 if self.impact_time>0. {
     // Advance the launch at 20 Hz while the six substeps per tick keep rendering
     // and collision continuous. Only the first grounded interval uses floor drag.
     let mut left=dt;
     while left>1e-7 {
         let part=left.min(self.impact_time);
         self.pos+=(Vec3::Y*self.vel.y+self.kb)*part;
         self.impact_time-=part;
         left-=part;
         if self.impact_time<1e-6 {
             self.vel.y=(self.vel.y-1.6)*0.98;
             self.kb*=if self.impact_ground{0.546}else{0.91};
             self.impact_ground=false;
             self.impact_time=COMBAT_TICK;
         }
     }
 }else{
     if grounded && self.vel.y<=0. {
         self.vel.y=0.;
         self.fall_step=0.;
     }else{
         // 20 Hz ballistic samples, with continuous sweep between them so
         // a short tap, a platform crossing and the apex stay reproducible.
         if self.fall_step<=0. {
             self.fall_step=COMBAT_TICK;
             if self.vel.y==0. {self.vel.y=-1.6*0.98;}
         }
         let mut left=dt;
         while left>1e-7 {
             let part=left.min(self.fall_step);
             self.pos.y+=self.vel.y*part;
             left-=part;
             self.fall_step-=part;
             if self.fall_step<1e-6 {
                 self.vel.y=(self.vel.y-1.6)*0.98;
                 // Velocities below 0.005 metres per tick stop at the apex.
                 if self.vel.y.abs()<0.005/COMBAT_TICK {self.vel.y=0.;}
                 self.fall_step=COMBAT_TICK;
             }
         }
     }
     self.pos+=self.kb*dt;
     self.kb*=(-dt*(if grounded && self.vel.y<=0.{12.1}else{2.55})).exp();
 }
 if let Some(i)=self.course{self.land_on_course(before,i)}else if self.build_mode{
     let on_meadow=self.build_decks.first().is_some_and(|d|d.supports(before));
     let step=crate::platforms::sweep(before,self.pos,&self.build_decks,self.input.shift&&!on_meadow);
     self.pos=step.pos;
     for axis in 0..3{if step.contact[axis]{self.vel[axis]=0.;self.kb[axis]=0.;}}
     if step.contact[1]||step.floor.is_some(){self.vel.y=0.;self.fall_step=0.;self.takeoff=0.;}
     self.limit_build_radius();
     let floor=self.floor_height();
     if self.pos.y<=floor+0.001 {
         self.pos.y=floor;
         self.vel.y=0.;
         self.kb.y=0.;
         self.impact_time=0.;
         self.impact_ground=false;
         self.fall_step=0.;
         self.takeoff=0.;
     }
 }else{
 if self.pos.y<0.{self.pos.y=0.;self.vel.y=0.;self.impact_time=0.;self.fall_step=0.;self.impact_ground=false;}
 self.pos.x=self.pos.x.clamp(-ARENA_LIMIT,ARENA_LIMIT);self.pos.z=self.pos.z.clamp(-ARENA_LIMIT,ARENA_LIMIT);
 if self.pos.x==before.x {self.vel.x=0.;self.kb.x=0.} if self.pos.z==before.z {self.vel.z=0.;self.kb.z=0.}
 }
 self.gait+=(self.pos-before).xz().length().min(self.vel.xz().length()*dt)*2.9;
 }
 // Intersect the actual eye ray with the player's selection box. Looking
 // over a head or past a shoulder must miss even at point blank range.
 pub fn reaches(&self, target:&Hero)->bool {
     self.intersection(target,self.yaw,self.pitch).is_some()
 }
 fn intersection(&self,target:&Hero,yaw:f32,pitch:f32)->Option<Vec3> {
     // An AI swing must pass the ordinary ray check AND a shorter centre
     // limit. Resolve on the live post-movement pose, even on a diagonal.
     if self.bot && (target.pos-self.pos).xz().length_squared()>self.level.melee_limit().powi(2){return None}
     let origin=self.eye()-target.pos;
     let ray=look(yaw,pitch);
     let side=PLAYER_HALF_WIDTH;
     let min=vec3(-side,0.,-side);
     let max=vec3(side,PLAYER_HEIGHT,side);
     let (mut near,mut far)=(0.0_f32,REACH);
     for axis in 0..3 {
         if ray[axis].abs()<1e-6 {
             if !(min[axis]..=max[axis]).contains(&origin[axis]) {return None}
             continue
         }
         let t0=(min[axis]-origin[axis])/ray[axis];
         let t1=(max[axis]-origin[axis])/ray[axis];
         near=near.max(t0.min(t1));
         far=far.min(t0.max(t1));
         if near>far {return None}
     }
     Some(self.eye()+ray*near)
 }
 fn hit(&mut self,dir:Vec3,dmg:i32,sprint:Option<Vec3>,critical:bool,launch:Launch){
     // A larger follow-up during immunity only deals its excess, with no second launch.
     let fresh=self.flash<=0.;
     let delta=if fresh {dmg} else {dmg-self.last_damage};
     if delta<=0 {return}
     self.last_damage=dmg;
     self.recovery=RECOVERY_INTERVAL;
     self.hp=(self.hp-if self.blocking{(delta+1)/2}else{delta}).max(0);
     self.crit=critical;
     if !fresh {return}
     self.flash=DAMAGE_WINDOW;
     self.launch_from_contact(dir,sprint,launch);
 }
 fn launch_from_contact(&mut self,dir:Vec3,sprint:Option<Vec3>,launch:Launch){
     self.vel.x*=0.5;
     self.vel.z*=0.5;
     self.takeoff=0.;
     self.fall_step=0.;
     self.impact_time=COMBAT_TICK;
     self.impact_ground=self.pos.y<=0.001;
     self.kb=self.kb*0.5+dir*(0.4/COMBAT_TICK);
     self.vel.y=launch.vertical(self.vel.y,self.impact_ground,sprint.is_some());
     if let Some(aim)=sprint {
         self.kb+=aim*(0.5/COMBAT_TICK);
     }
 }

}
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Bolt{
 pub pos:Vec3,pub v:Vec3,pub owner:u32,pub target:u32,pub dmg:i32,
 // Local body offset, local direction and expiry for arrows embedded in a player.
 #[serde(default)] pub embedded:Option<(Vec3,Vec3,f32)>,
}
#[derive(Serialize,Deserialize,Clone,Default,Debug)]
pub struct World{#[serde(default)] pub launch:Launch,pub p:Vec<Hero>,pub arrows:Vec<Bolt>,pub chat:Vec<String>,pub time:f32}
#[derive(Serialize,Deserialize,Clone,Debug)]
pub enum Cmd{Join(String,usize),Controls(Input),Talk(String),Queue(usize),Cancel,Duel(u32,usize),Accept,Decline,Leave,Bot(usize),Practice(usize,Difficulty),Rematch,Course,Checkpoint}
fn projectile_contact(start:Vec3,end:Vec3,height:f32)->bool {
    projectile_contact_time(start,end,height).is_some()
}
fn projectile_contact_time(start:Vec3,end:Vec3,height:f32)->Option<f32> {
    let d=end-start;
    let (mut lo,mut hi)=(0.0_f32,1.0_f32);
    if d.y.abs()<1e-6 {
        if !(0.0..=height).contains(&start.y){return None}
    }else{
        let a=-start.y/d.y;
        let b=(height-start.y)/d.y;
        lo=lo.max(a.min(b));
        hi=hi.min(a.max(b));
        if lo>hi{return None}
    }
    let t=(-start.xz().dot(d.xz())/d.xz().length_squared().max(1e-10)).clamp(lo,hi);
    ((start+d*t).xz().length_squared()<=0.46*0.46).then_some(t)
}
impl World{
 pub fn get(&self,id:u32)->Option<&Hero>{self.p.iter().find(|p|p.id==id)}
 pub fn at(&self,id:u32)->Option<usize>{self.p.iter().position(|p|p.id==id)}
 fn pair(&mut self,x:u32,y:u32,m:usize){
 if x==y||m>2||![x,y].iter().all(|id|self.get(*id).is_some_and(|p|p.enemy==0)){return}
 for p in &mut self.p{if p.id==x||p.id==y{
 let (bot,level)=(p.bot,p.level);
 p.reset();p.bot=bot;p.level=level;
 if bot{
     let seed=p.id.wrapping_mul(2654435761)^self.time.to_bits();
     p.brain=Some(Box::new(bot::Brain::new(level,seed)));
 }
 p.waiting=bot;p.enemy=if p.id==x{y}else{x};p.mode=m;
 let start=if m==1{9.6}else{6.3};
 p.pos=vec3(0.,0.,if p.id==x{start}else{-start});p.yaw=if p.id==x{0.}else{std::f32::consts::PI};p.pitch=-0.04;
 p.input=Input{yaw:p.yaw,pitch:p.pitch,..Default::default()};p.gear[0]=if m==1{2}else{1};if m==0{p.gear[1]=2;p.gear[2]=3}
 }else if p.invite==x||p.invite==y{p.invite=0}}
 }
 pub fn remove(&mut self,id:u32){
 self.act(id,Cmd::Leave);self.p.retain(|p|p.id!=id);for p in &mut self.p{if p.invite==id{p.invite=0}}
 }
 pub fn act(&mut self,id:u32,cmd:Cmd){
 if let Cmd::Join(n,k)=cmd{
 if self.p.len()<MAX_HEROES&&self.get(id).is_none(){
 let s:String=n.trim().chars().filter(|c|c.is_alphanumeric()||*c=='_').take(14).collect();
 self.p.push(Hero::new(id,if s.is_empty(){format!("Guest{id}")}else{s},k))}
 return}
 let Some(i)=self.at(id) else{return};let target=self.p[i].enemy;
 match cmd{
 Cmd::Controls(mut c)=>{
 if target!=0 && (c.x!=0. || c.z!=0. || c.jump || c.attack || c.hold) {
     if let Some(j)=self.at(target) {
         if self.p[j].bot && self.p[j].enemy==id { self.p[j].waiting=false; }
     }
 }
 let p=&mut self.p[i];c.x=c.x.clamp(-1.,1.);c.z=c.z.clamp(-1.,1.);c.pitch=c.pitch.clamp(-PITCH_LIMIT,PITCH_LIMIT);c.slot=c.slot.min(8);c.yaw%=6.2831855;
 // A transport may deliver a release and re-press together between ticks.
 // A held sprint request can end while W stays down. A double tap, in
 // contrast, is latched by walk() until forward movement is interrupted.
 if (p.input.sprint && !c.sprint && !c.tapped) || c.z<=0. || c.shift || (c.hold && matches!(p.gear[c.slot],1|2)) {
     p.running=false;
     p.spent=false;
     p.sprint_delay=0.;
 }
 if c.z>=0.8 {c.tapped|=p.input.tapped;}
 p.cast|=c.hold && (!p.input.hold || p.input.slot!=c.slot) && p.gear[c.slot]==3;
 p.jump_pending|=c.jump;
 // Keep the first click's view and hotbar selection even if another packet
 // arrives before this fixed step. Never use client coordinates for reach.
 if target!=0 && c.attack && p.strike.is_none(){p.strike=Some(c)}
 c.attack|=p.input.attack;c.drop|=p.input.drop;p.input=c;
 }
 Cmd::Talk(s)=>{
 let txt:String=s.trim().chars().filter(|ch|!ch.is_control()).take(100).collect();
 if !txt.is_empty(){self.chat.push(format!("{}  {}",self.p[i].name,txt));if self.chat.len()>12{self.chat.remove(0);}}
 }
 Cmd::Leave=>{
 if let Some(j)=self.at(target){if self.p[j].enemy==id && self.p[j].result==0{self.p[j].result=1;self.p[j].elapsed=0.;}}
 self.p[i].reset();self.p.retain(|p|!(p.bot&&p.id==target));self.arrows.retain(|b|b.owner!=id&&b.target!=id)
 }
 Cmd::Rematch if self.p[i].result!=0=>{
     let Some(j)=self.at(target) else {return};
     if self.p[j].enemy!=id || self.p[j].result==0 {return}
     self.p[i].rematch=true;
     if self.p[j].bot || self.p[j].rematch {
         let mode=self.p[i].mode;
         self.arrows.retain(|b|b.owner!=id && b.owner!=target);
         self.p[i].enemy=0;
         self.p[j].enemy=0;
         self.pair(id,target,mode);
     }
 }
 _ if target!=0=>{}
 Cmd::Course=>{
    let p=&mut self.p[i];
    if p.course.is_some(){p.course_spawn(None)}
    else{p.checkpoint=0;p.course_spawn(Some(0))}
 }
 Cmd::Checkpoint if self.p[i].course.is_some()=>{
    let p=&mut self.p[i];
    if p.checkpoint==crate::course::FINISH{p.checkpoint=0}
    p.course_spawn(Some(p.checkpoint))
 }
 Cmd::Cancel=>self.p[i].queue=false,
 Cmd::Queue(m) if m<3=>{
 if let Some(j)=self.p.iter().find(|p|p.id!=id&&p.queue&&p.mode==m){self.pair(id,j.id,m)}
 else{self.p[i].mode=m;self.p[i].queue=true}
 }
 Cmd::Duel(j,m) if id!=j&&m<3=>if let Some(q)=self.p.iter_mut().find(|p|p.id==j&&p.enemy==0&&p.invite==0){q.invite=id;q.invite_t=25.;q.imode=m},
 Cmd::Accept=>{let p=&self.p[i];self.pair(id,p.invite,p.imode)},
 Cmd::Decline=>self.p[i].invite=0,
 Cmd::Bot(m)=>self.act(id,Cmd::Practice(m,Difficulty::Rookie)),
 Cmd::Practice(m,level) if m<3&&self.p.len()<MAX_HEROES=>{
 let mut rival=Hero::new(1000000+id,"Ember Bot".into(),(self.p[i].skin+1)%3);rival.bot=true;
 rival.level=level;let y=rival.id;self.p.push(rival);self.pair(id,y,m)
 }
 _=>{}
 }}
 pub fn update(&mut self,dt:f32){
 self.time+=dt;
 self.drive_bots(dt);
 let mut hits=Vec::new();
 // Decide bot input from the same starting positions, then move both players
 // before testing contact or reach. Client join order must not affect trades.
 let mut starts=[Vec3::ZERO;MAX_HEROES];
 for (pos,p) in starts.iter_mut().zip(&self.p){*pos=p.pos}
 let mut swings=Vec::new();
 let mut interrupts=Vec::new();
 for i in 0..self.p.len(){
 let enemy=self.p[i].enemy;let other=self.at(enemy).map(|j|starts[j]);
 let p=&mut self.p[i];
 if p.invite>0{p.invite_t-=dt;if p.invite_t<=0.{p.invite=0}}
 if let Some(contact)=&mut p.contact{
     contact.age+=dt;
     if contact.age>=0.34{p.contact=None;}
 }
 if p.result!=0{continue}
 if enemy==0{p.walk(dt);p.attack=(p.attack-dt).max(0.);if p.input.attack&&p.attack<=0.11{p.attack=0.22}p.input.attack=false;p.input.drop=false;continue}
 if other.is_none(){continue}
 if p.waiting {continue}
 p.elapsed+=dt;
 p.combo_time=(p.combo_time-dt).max(0.);
 if p.combo_time==0. {p.combo=0;}
 if p.hp>0 && p.hp<100 {
     p.recovery-=dt;
     if p.recovery<=0.0001 {
         p.hp=(p.hp+5).min(100);
         p.recovery=RECOVERY_INTERVAL;
     }
 }
 p.attack=(p.attack-dt).max(0.);p.flash=(p.flash-dt).max(0.);if p.flash<1e-6{p.flash=0.}
 let c=p.input;p.input.attack=false;p.input.drop=false;
 // A cast's visual timer must never suppress the first click after a swap.
 if p.slot!=c.slot {p.attack=0.;}
 p.slot=c.slot;
 let dir=forward(c.yaw);
 if let Some((at,slot,w,when))=p.drop{if self.time>when&&p.pos.distance(at)<1.25{p.gear[slot]=w;p.drop=None}}
 if c.drop&&p.drop.is_none()&&p.weapon()>0{let mut at=p.pos+dir*1.8;at.y=0.;at=at.clamp(Vec3::splat(-ARENA_LIMIT+0.1),Vec3::splat(ARENA_LIMIT-0.1));p.drop=Some((at,p.slot,p.weapon(),self.time+0.65));p.gear[p.slot]=0;}
 if p.weapon()!=3 {p.float=None}
 else if p.cast {
     if p.float.is_some(){p.float=None}
     else {
         let aim=look(c.yaw,c.pitch);
         p.float=Some((p.eye()+aim*0.32,aim*18.+Vec3::Y*1.25));
         p.attack=0.22;
     }
 }
 p.cast=false;
 let click=p.strike.take().unwrap_or(c);
 let can_swing=!(p.blocking && click.hold && p.gear[click.slot]==1);
 p.blocking=p.weapon()==1&&c.hold;
 if p.weapon()!=2{p.charge=0.}
 if p.weapon()==2&&c.hold{p.charge=(p.charge+dt).min(1.)}
 else if p.charge>0.{
 let power=p.charge*(p.charge+2.)/3.;if power>=0.1{
 p.score.arrows=p.score.arrows.saturating_add(1);
 let aim=look(c.yaw,c.pitch);self.arrows.push(Bolt{pos:p.eye()+aim*0.37,v:aim*power*ARROW_SPEED,owner:p.id,target:enemy,dmg:(BOW_DAMAGE*power).ceil() as i32,embedded:None});}
 p.charge=0.
 }
 p.walk(dt);
 if c.attack && can_swing && p.charge==0. {
     // Repeated clicks still test for hits while the hand completes its arc.
     if p.attack<=0.11 {p.attack=0.22}
     swings.push((i,click))
 }
 }

 for i in 0..self.p.len() {
     let p=&self.p[i];
     if p.enemy==0 || p.id>p.enemy || p.result!=0 {continue}
     let Some(j)=self.at(p.enemy) else {continue};
     let offset=(self.p[j].pos-p.pos).xz();
     let distance=offset.length();
     if distance>=0.82 {continue}
     let axis=offset.try_normalize().unwrap_or(Vec2::X);
     let push=vec3(axis.x,0.,axis.y)*(0.82-distance)*0.5;
     for (k,delta) in [(i,-push),(j,push)] {
         let pos=&mut self.p[k].pos;
         pos.x=(pos.x+delta.x).clamp(-ARENA_LIMIT,ARENA_LIMIT);
         pos.z=(pos.z+delta.z).clamp(-ARENA_LIMIT,ARENA_LIMIT);
     }
 }
 // The float and its target both move during a fixed step. Sweep the
 // segment relative to the same post-movement body as an arrow.
 for i in 0..self.p.len() {
     let p=&self.p[i];
     let Some((start,mut velocity))=p.float else {continue};
     if p.result!=0 {continue}
     let Some(j)=self.at(p.enemy) else {continue};
     let target=&self.p[j];
     let end=start+velocity*dt;
     velocity.y-=16.*dt;
     let active=if projectile_contact(start-starts[j],end-target.pos,PLAYER_HEIGHT+0.07){
         interrupts.push(Knock{target:p.enemy,heading:velocity.xz().normalize_or_zero().extend(0.).xzy(),
             damage:0,sprint:None,kind:Kind::Rod,at:end});
         None
     }else if end.y<0. || end.distance(p.eye())>12. || end.xz().abs().max_element()>ARENA_LIMIT+0.3{
         None
     }else{Some((end,velocity))};
     self.p[i].float=active;
 }
 for (i,click) in swings {
     let p=&self.p[i];
     let Some(q)=self.get(p.enemy) else {continue};
     let Some(at)=p.intersection(q,click.yaw,click.pitch) else {continue};
     let delta=q.pos-p.pos;
     let dir=vec3(delta.x,0.,delta.z).normalize_or_zero();
     let crit=p.vel.y<0. && p.pos.y>0.;
     let dmg=if p.gear[click.slot]==1{SWORD_DAMAGE}else{2};
     let damage=if crit{dmg*3/2}else{dmg};
     if q.flash>0. && damage<=q.last_damage {continue}
     hits.push(Knock{target:q.id,heading:dir,damage,sprint:p.running.then(||forward(click.yaw)),
         kind:if crit{Kind::Critical}else{Kind::Strike},at});
     if p.running {
         let p=&mut self.p[i];
         p.running=false;p.spent=true;p.sprint_delay=COMBAT_TICK;
         p.vel.x*=0.6;p.vel.z*=0.6;p.kb.x*=0.6;p.kb.z*=0.6;
     }
 }
 let ps=&self.p;
 let now=self.time;
 self.arrows.retain_mut(|b|{
 if let Some((offset,direction,expires))=b.embedded {
     if now>=expires{return false}
     if let Some(p)=ps.iter().find(|p|p.id==b.target){
         let rotation=Quat::from_rotation_y(-p.yaw);
         b.pos=p.pos+rotation*offset;
         b.v=rotation*direction;
         return true
     }
     return false
 }
 let old=b.pos;
 b.pos+=b.v*dt;
 b.v*=0.99f32.powf(dt/COMBAT_TICK);
 b.v.y-=0.05*dt/(COMBAT_TICK*COMBAT_TICK);
 if let Some((j,p))=ps.iter().enumerate().find(|(_,p)|p.id==b.target&&p.result==0){
 // Test the entire travelled segment in target-relative space. A fast
 // projectile can cross a moving player's shoulder between fixed steps.

 if let Some(t)=projectile_contact_time(old-starts[j],b.pos-p.pos,PLAYER_HEIGHT+0.07){
 let direction=b.v.normalize_or_zero();
 let heading=b.v.xz().normalize_or_zero().extend(0.).xzy();
 let point=old.lerp(b.pos,t);
 let target_at=starts[j].lerp(p.pos,t);
 let embedded=point-direction*0.05;
 let to_local=Quat::from_rotation_y(p.yaw);
 b.pos=embedded;
 b.v=direction;
 b.embedded=Some((to_local*(embedded-target_at),to_local*direction,now+10.));
 hits.push(Knock{target:p.id,heading,damage:b.dmg,sprint:None,kind:Kind::Arrow,at:point});return true}
 }else{return false}
 b.pos.y>0.&&b.pos.y<40.&&b.pos.xz().abs().max_element()<ARENA_LIMIT+0.7
 });
 for interrupt in interrupts {self.resolve(interrupt);}
 let mut confirmed=Vec::new();
 for hit in hits{
     if let Some(pair)=self.resolve(hit){confirmed.push(pair);}
 }
 // Trades end both streaks independent of iteration order.
 for &(victim,_) in &confirmed {
     if let Some(j)=self.at(victim){self.p[j].combo=0;self.p[j].combo_time=0.;}
 }
 for &(_,owner) in &confirmed {
     if confirmed.iter().any(|&(victim,_)|victim==owner){continue}
     if let Some(j)=self.at(owner){
         let p=&mut self.p[j];
         p.combo=p.combo.saturating_add(1);
         p.combo_time=2.0;
         p.score.longest=p.score.longest.max(p.combo);
     }
 }
 for i in 0..self.p.len(){
 let a=&self.p[i];if a.enemy==0||a.result!=0{continue}
 if let Some(j)=self.at(a.enemy){let b=&self.p[j];if a.hp==0||b.hp==0{
 let r=if a.hp==b.hp{2}else if a.hp>b.hp{1}else{-1};self.p[i].result=r;self.p[j].result=if r==2{2}else{-r}
 }}}
 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn playable_character_roster_is_limited_to_three_choices(){
        for request in 0..12 { assert!(Hero::new(request, String::new(), request as usize).skin < 3); }
    }

    fn lobby() -> World {
        let mut w = World::default();
        for id in 1..=3 {
            w.act(id, Cmd::Join(format!("Hero{id}"), id as usize));
        }
        w
    }

    #[test]
    fn leaving_old_results_cannot_end_another_duel() {
        let mut w = lobby();
        w.pair(1, 2, 0);
        w.act(1, Cmd::Leave);
        assert_eq!(w.get(2).unwrap().result, 1);
        w.pair(1, 3, 2);
        w.remove(2);
        assert_eq!(w.get(1).unwrap().result, 0);
        assert_eq!(w.get(1).unwrap().enemy, 3);
        assert_eq!(w.get(3).unwrap().enemy, 1);
    }

    #[test]
    fn queues_match_only_same_mode_and_assign_equipment() {
        for mode in 0..3 {
            let mut w = lobby();
            w.act(1, Cmd::Queue(mode));
            w.act(2, Cmd::Queue((mode + 1) % 3));
            w.act(3, Cmd::Queue(mode));
            let p = w.get(1).unwrap();
            assert_eq!(p.enemy, 3);
            assert!(w.get(2).unwrap().queue);
            assert_eq!(p.gear[..2], [[1, 2], [2, 0], [1, 0]][mode]);
        }
    }

    #[test]
    fn stationary_feet_at_wall_and_jump_lands() {
        let mut p = Hero::new(1, "Knight".into(), 0);
        p.pos = vec3(0., 0., -ARENA_LIMIT);
        p.input = Input { z: 1., jump: true, ..Default::default() };
        p.walk(STEP);
        assert!(p.pos.y > 0.);
        p.input.jump = false;
        for _ in 0..120 { p.walk(STEP); }
        assert_eq!(p.gait, 0.);
        assert_eq!(p.vel, Vec3::ZERO);
        assert_eq!(p.pos.y, 0.);
    }

    #[test]
    fn blocking_and_damage_window() {
        let mut p = Hero::new(2, "Scout".into(), 1);
        p.blocking = true;
        p.hit(Vec3::X, 18, None, false,Launch::Classic);
        p.hit(Vec3::X, 18, None, false,Launch::Classic);
        assert_eq!(p.hp, 91);
    }

    #[test]
    fn charged_shot_reaches_opponent() {
        let mut w = lobby();
        w.pair(1, 2, 1);
        w.act(1, Cmd::Controls(Input { hold: true, pitch: 0.015, ..Default::default() }));
        for _ in 0..500 { w.update(STEP); }
        w.act(1, Cmd::Controls(Input { pitch: 0.015, ..Default::default() }));
        for _ in 0..90 { w.update(STEP); }
        assert!(w.get(2).unwrap().hp < 100);
    }

    #[test]
    fn quick_jump_survives_release_before_next_tick() {
        let mut w = lobby();
        w.act(1, Cmd::Controls(Input { jump: true, ..Default::default() }));
        w.act(1, Cmd::Controls(Input::default()));
        w.update(STEP);
        assert!(w.get(1).unwrap().vel.y > 0.);
        for _ in 0..120 { w.update(STEP); }
        assert_eq!(w.get(1).unwrap().pos.y, 0.);
    }

    #[test]
    fn simultaneous_swings_trade_regardless_of_join_order() {
        for reversed in [false, true] {
            let mut w = lobby();
            w.pair(1, 2, 2);
            if reversed { w.p.reverse(); }
            for p in w.p.iter_mut().filter(|p| p.enemy != 0) {
                p.pos.z = p.pos.z.signum() * 1.72;
                p.vel = forward(p.yaw) * 4.;
                p.elapsed = 80.;
                p.hp = SWORD_DAMAGE;
                p.input.z = 1.;
                p.input.attack = true;
            }
            w.update(STEP);
            for id in [1, 2] {
                let p = w.get(id).unwrap();
                assert_eq!((p.hp, p.result), (0, 2));
            }
        }
    }

    #[test]
    fn contact_cannot_push_players_through_walls() {
        let mut w = lobby();
        w.pair(1, 2, 0);
        for p in &mut w.p[..2] {
            p.elapsed = 70.;
            p.pos = vec3(ARENA_LIMIT, 0., ARENA_LIMIT);
        }
        for _ in 0..20 { w.update(STEP); }
        let (a,b) = (w.p[0].pos,w.p[1].pos);
        assert!(a.distance(b) > 0.81);
        assert!(a.max_element() <= ARENA_LIMIT && b.max_element() <= ARENA_LIMIT);
    }

    #[test]
    fn rematch_needs_both_players_and_resets_round() {
        let mut w = lobby();
        w.pair(1, 2, 1);
        w.act(1, Cmd::Rematch);
        assert!(!w.p[0].rematch);
        w.p[0].hp = 0;
        w.update(STEP);
        w.act(1, Cmd::Rematch);
        w.act(1, Cmd::Rematch);
        assert_eq!(w.p[0].result, -1);
        w.act(2, Cmd::Rematch);
        for p in &w.p[..2] {
            assert_eq!((p.hp, p.result, p.mode, p.weapon()), (100, 0, 1, 2));
            assert!(!p.rematch && p.elapsed == 0.);
        }
    }

    #[test]
    fn rematch_cannot_pull_opponent_from_new_match() {
        let mut w = lobby();
        w.pair(1, 2, 0);
        w.act(2, Cmd::Leave);
        w.pair(2, 3, 1);
        w.act(1, Cmd::Rematch);
        assert_eq!(w.get(2).unwrap().enemy, 3);
        assert!(!w.get(1).unwrap().rematch);
    }

    #[test]
    fn bot_replays_without_creating_another_rival() {
        let mut w = lobby();
        w.act(1, Cmd::Bot(2));
        let rival = w.p[0].enemy;
        w.p[0].hp = 0;
        w.update(STEP);
        w.act(1, Cmd::Rematch);
        assert_eq!(w.p.len(), 4);
        assert!(w.get(rival).unwrap().bot);
        assert_eq!(w.p[0].result, 0);
    }

    fn close_duel() -> World {
        let mut w=lobby();
        w.pair(1,2,2);
        w.p[0].pos=Vec3::ZERO;
        w.p[1].pos=vec3(0.,0.,-2.6);
        w
    }

    #[test]
    fn selection_box_respects_aim_pitch_and_three_metre_reach() {
        let mut w=close_duel();
        w.p[1].pos.z=-3.29;
        assert!(w.p[0].reaches(&w.p[1]));
        w.p[1].pos.z=-3.31;
        assert!(!w.p[0].reaches(&w.p[1]));
        w.p[1].pos=vec3(0.41,0.,-2.);
        assert!(!w.p[0].reaches(&w.p[1]));
        w.p[1].pos.x=0.;
        w.p[0].pitch=0.55;
        assert!(!w.p[0].reaches(&w.p[1]));
    }

    #[test]
    fn live_contacts_use_ray_entry_for_moving_pairs_in_both_directions(){
        for angle in [0.0f32,0.52,0.785,1.29,2.42,-2.5] {
            let axis=forward(angle);
            let edge=REACH+PLAYER_HALF_WIDTH/axis.xz().abs().max_element();
            for sign in [-1.,1.] {
                for reverse in [false,true] {
                    let mut w=close_duel();
                    if reverse { w.p.swap(0,1); }
                    w.p[0].pos=Vec3::ZERO;
                    w.p[1].pos=axis*edge;
                    for (i,yaw) in [angle,angle+std::f32::consts::PI].into_iter().enumerate(){
                        let p=&mut w.p[i];
                        p.input=Input{yaw,z:sign,attack:true,..Default::default()};
                        p.vel=forward(yaw)*WALK*sign;
                    }
                    w.update(STEP);
                    assert_eq!(w.get(3).unwrap().hp,100,"plaza bystander");
                    for p in &w.p[..2]{
                        assert_eq!(p.hp<100,sign>0.);
                        if let Some((_,cm))=p.score.received {
                            let attacker=w.get(p.enemy).unwrap();
                            let ray=attacker.eye().distance(p.contact.unwrap().point);
                            assert!(ray<=REACH && (ray*100.-cm as f32).abs()<=0.51);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn guard_and_crouch_keep_the_vanilla_selection_box(){
        let mut w=close_duel();
        w.p[1].pos.z=-3.15;
        w.p[1].low=0.24;
        w.p[1].blocking=true;
        assert!((w.p[1].eye().y-1.54).abs()<1e-5);
        w.p[0].input=Input{pitch:0.05,attack:true,..Default::default()};
        w.p[1].input=Input{shift:true,hold:true,..Default::default()};
        w.update(STEP);
        assert_eq!(w.p[1].contact.unwrap().kind,Kind::Guard);
        assert_eq!(w.p[1].score.received,Some((Kind::Strike,285)));
    }

    #[test]
    fn bot_melee_distance_is_shorter_in_every_direction_and_cannot_bypass_aim(){
        let mut w=close_duel();
        let (p,q)=w.p.split_at_mut(1);
        let (attacker,target)=(&mut p[0],&mut q[0]);
        attacker.pos=Vec3::ZERO;
        for level in Difficulty::ALL{
            attacker.level=level;
            for j in 0..32{
                let yaw=j as f32*std::f32::consts::TAU/32.;
                let f=forward(yaw);
                attacker.bot=true;
                target.pos=f*(level.melee_limit()-0.001);
                assert!(attacker.intersection(target,yaw,0.).is_some());
                assert!(attacker.intersection(target,yaw+0.6,0.).is_none());
                target.pos=f*(level.melee_limit()+0.001);
                assert!(attacker.intersection(target,yaw,0.).is_none());
                attacker.bot=false;
                assert!(attacker.intersection(target,yaw,0.).is_some());
            }
        }
    }

    #[test]
    fn release_rearms_sprint_even_between_ticks() {
        let mut w=close_duel();
        let mut run=Input{z:1.,sprint:true,attack:true,..Default::default()};
        w.act(1,Cmd::Controls(run));
        w.update(STEP);
        assert!(w.p[0].spent && !w.p[0].running && w.p[1].kb.length()>10.);
        run.attack=false;
        w.act(1,Cmd::Controls(run));
        w.update(STEP);
        assert!(!w.p[0].running);
        w.act(1,Cmd::Controls(Input::default()));
        w.act(1,Cmd::Controls(run));
        w.update(STEP);
        assert!(w.p[0].running);
    }

    #[test]
    fn held_sprint_and_double_tap_rearm_differently() {
        for held in [false,true]{
            let mut w=close_duel();
            let click=Input{z:1.,sprint:held,tapped:!held,attack:true,..Default::default()};
            w.act(1,Cmd::Controls(click));
            w.update(STEP);
            assert!(w.p[0].spent&&!w.p[0].running);
            for _ in 0..5{w.update(STEP);}
            assert!(!w.p[0].running);
            w.update(STEP);
            assert_eq!(w.p[0].running,held);
            for _ in 0..12{w.update(STEP);}
            assert_eq!(w.p[0].running,held);
        }
    }

    #[test]
    fn slowed_strafe_and_braking_use_the_input_scale_before_the_cap(){
        let mut h=Hero::new(1,"".into(),0);
        h.pos=Vec3::ZERO;
        h.input=Input{x:1.,z:1.,shift:true,..Default::default()};
        h.blocking=true;
        for _ in 0..6{h.walk(STEP);}
        assert!((h.pos.x-0.098*0.3*0.2).abs()<0.00005);
        assert!((h.pos.z+0.098*0.3*0.2).abs()<0.00005);
        h.input=Input{z:1.,..Default::default()};h.blocking=false;
        for _ in 0..120{h.walk(STEP);}
        h.input.z=0.;
        for _ in 0..42 {h.walk(STEP);}
        assert_eq!(h.vel,Vec3::ZERO);
    }

    #[test]
    fn holding_guard_requires_release_to_attack_again() {
        let mut w=close_duel();
        for attack in [false,true] {
            w.act(1,Cmd::Controls(Input{hold:true,attack,..Default::default()}));
            w.update(STEP);
        }
        assert_eq!(w.p[1].hp,100);
        w.act(1,Cmd::Controls(Input{attack:true,..Default::default()}));
        w.update(STEP);
        assert_eq!(w.p[1].hp,94);
    }

    #[test]
    fn damage_window_accepts_only_excess_then_expires() {
        let mut w=close_duel();
        w.p[0].hit(Vec3::X,18,None,false,Launch::Classic);
        let kb=w.p[0].kb;
        w.p[0].hit(Vec3::X,27,Some(Vec3::X),true,Launch::Classic);
        assert_eq!((w.p[0].hp,w.p[0].kb),(73,kb));
        for _ in 0..59 {w.update(STEP)}
        w.p[0].hit(Vec3::X,18,None,false,Launch::Classic);
        assert_eq!(w.p[0].hp,73);
        w.update(STEP);
        w.p[0].hit(Vec3::X,18,None,false,Launch::Classic);
        assert_eq!(w.p[0].hp,55);
    }

    #[test]
    fn falling_crit_and_unlimited_round() {
        let mut w=close_duel();
        for _ in 0..14400 {w.update(STEP)}
        assert!(w.p[0].elapsed>119. && w.p[0].result==0);
        w.p[0].pos.y=0.25;
        w.p[0].vel.y=-1.;
        w.p[0].input.attack=true;
        w.update(STEP);
        assert_eq!(w.p[1].hp,91);
        assert!(w.p[1].crit);
    }

    #[test]
    fn first_steps_reversal_and_braking_follow_the_ground_tick_curve() {
        let mut h=Hero::new(1,"".into(),0);
        h.pos=Vec3::ZERO;
        h.input.yaw=0.;
        let mut speed=0.;
        for key in [1.,1.,1.,0.,-1.,-1.,0.,1.] {
            let before=h.pos;
            h.input.x=key;
            for _ in 0..6 {h.walk(STEP)}
            speed=speed*0.546+key*0.098;
            assert!((h.pos.x-before.x-speed).abs()<0.0001,
                "travel {} expected {speed}",h.pos.x-before.x);
        }
    }

    #[test]
    fn jump_has_a_measured_takeoff_apex_and_landing() {
        let mut h=Hero::new(1,"".into(),0);
        h.pos=Vec3::ZERO;
        h.input.jump=true;
        for tick in 1..=12{
            for _ in 0..6{h.walk(STEP);h.input.jump=false;}
            let height=h.pos.y;
            if tick==1{assert!((height-0.42).abs()<0.0002);}
            if tick==5||tick==6{assert!((height-1.249187).abs()<0.0002,"apex {height}");}
            if tick==12{assert_eq!(height,0.);}
        }
    }

    #[test]
    fn steady_speed_and_diagonal_limit() {
        for (sprint,speed) in [(false,WALK),(true,SPRINT)] {
            for x in [0.,1.] {
                let mut h=Hero::new(1,"test".into(),0);
                h.pos=Vec3::ZERO;
                h.input=Input{x,z:1.,sprint,..Default::default()};
                for _ in 0..120 {h.walk(STEP)}
                let expected=if x==0.{speed}else{speed/0.98};
                assert!((h.vel.length()-expected).abs()<0.001);
            }
        }
    }

    #[test]
    fn practice_pacing() {
        for mode in 0..3 {
            let mut w=lobby();
            w.act(1,Cmd::Bot(mode));
            w.act(1,Cmd::Controls(Input{attack:true,..Default::default()}));
            let mut first=None;
            let mut hits=0;
            for _ in 0..120*90 {
                let hp=w.p[0].hp;
                w.update(STEP);
                let me=&w.p[0];
                if me.hp<hp {first.get_or_insert(me.elapsed);hits+=1;}
                if me.result!=0 {break}
            }
            assert!(first.is_some() && w.p[0].elapsed>=16. && w.p[0].result==-1, "mode {mode} ended at {}",w.p[0].elapsed);
            println!("{} first {:?} end {:.2} hits {} hp {}",MODES[mode],first,w.p[0].elapsed,hits,w.p[0].hp);
        }
    }

    #[test]
    fn practice_waits_for_movement_even_after_rematch() {
        let mut w=lobby();
        w.act(1,Cmd::Bot(0));
        let bot=w.p[0].enemy;
        for _ in 0..2 {
            w.act(1,Cmd::Controls(Input{yaw:1.,..Default::default()}));
            for _ in 0..1200 {w.update(STEP)}
            assert_eq!(w.p[0].hp,100);
            assert!(w.get(bot).unwrap().waiting);
            w.act(1,Cmd::Controls(Input{z:1.,..Default::default()}));
            assert!(!w.get(bot).unwrap().waiting);
            w.p[0].hp=0;
            w.update(STEP);
            w.act(1,Cmd::Rematch);
        }
    }

    #[test]
    fn recovery_needs_four_quiet_seconds_and_caps_at_full() {
        let mut w=close_duel();
        w.p[0].hit(Vec3::ZERO,6,None,false,Launch::Classic);
        for _ in 0..360 {w.update(STEP)}
        w.p[0].hit(Vec3::ZERO,6,None,false,Launch::Classic);
        for _ in 0..479 {w.update(STEP)}
        assert_eq!(w.p[0].hp,88);
        w.update(STEP);
        assert_eq!(w.p[0].hp,93);
        for _ in 0..960 {w.update(STEP)}
        assert_eq!(w.p[0].hp,100);
    }

    #[test]
    fn classic_rod_interrupts_once_without_damage_or_immunity() {
        let mut w=lobby();
        w.pair(1,2,0);
        w.p[1].pos.z=1.;
        w.act(1,Cmd::Controls(Input{slot:2,hold:true,..Default::default()}));
        w.update(STEP);
        assert!(w.p[0].float.is_some());
        for _ in 0..40 {w.update(STEP)}
        assert!(w.p[0].float.is_none() && w.p[1].kb.length()>1.);
        assert_eq!((w.p[1].hp,w.p[1].flash),(100,0.));
        for _ in 0..120{w.update(STEP)}
        assert!(w.p[0].float.is_none());
    }

    #[test]
    fn rod_reverses_a_sprint_without_spending_the_next_melee_hit() {
        for launch in [Launch::Low,Launch::Classic] {
            for swap in [false,true] {
                let mut w=lobby();
                w.launch=launch;
                w.pair(1,2,0);
                if swap {w.p.swap(0,1);}
                let (a,b)=(w.at(1).unwrap(),w.at(2).unwrap());
                w.p[a].pos=Vec3::Z*4.;
                w.p[b].pos=Vec3::NEG_Z*4.;
                w.p[b].vel.z=SPRINT;
                w.act(2,Cmd::Controls(Input{z:1.,sprint:true,yaw:std::f32::consts::PI,..Default::default()}));
                w.act(1,Cmd::Controls(Input{slot:2,hold:true,pitch:-0.045,..Default::default()}));
                for _ in 0..65 {
                    w.update(STEP);
                    if w.p[a].score.interrupts==1{break}
                }
                assert_eq!(w.p[a].score.interrupts,1);
                let contact=w.p[b].pos.z;
                assert!(w.p[b].impact_time>0.);
                for _ in 0..15{w.update(STEP);}
                let moved=contact-w.p[b].pos.z;
                assert!(moved>0.31,"running opponent retreated only {moved} at {launch:?}");
                assert_eq!((w.p[b].hp,w.p[b].flash,w.p[a].score.dealt),(100,0.,0));
                w.p[b].hit(Vec3::NEG_Z,6,None,false,launch);
                assert_eq!(w.p[b].hp,94);
            }
        }
    }

    #[test]
    fn a_grazing_rod_hits_between_samples_but_a_clear_miss_does_not() {
        for (x,contacts) in [(0.459,1),(0.47,0)] {
            let mut w=lobby();
            w.pair(1,2,0);
            w.p[0].pos=Vec3::Z*3.;
            w.p[1].pos=Vec3::ZERO;
            w.p[0].input.slot=2;
            w.p[0].float=Some((vec3(x,1.,0.075),-Vec3::Z*18.));
            w.update(STEP);
            assert_eq!(w.p[0].score.interrupts,contacts);
        }
    }

    #[test]
    fn cast_then_immediate_slot_switch_starts_a_fresh_sword_animation() {
        let mut w=lobby();
        w.pair(1,2,0);
        w.p[0].pos=Vec3::Z*2.2;
        w.p[1].pos=Vec3::ZERO;
        w.act(1,Cmd::Controls(Input{slot:2,hold:true,..Default::default()}));
        w.update(STEP);
        assert!(w.p[0].float.is_some());
        w.act(1,Cmd::Controls(Input{slot:0,attack:true,..Default::default()}));
        w.update(STEP);
        assert!(w.p[0].float.is_none());
        assert_eq!(w.p[0].attack,0.22);
        assert_eq!(w.p[1].hp,100-SWORD_DAMAGE);
    }
    #[test]
    fn switching_slots_retracts_rod_and_guard_rejects_it() {
        let mut w=lobby();
        w.pair(1,2,0);
        w.p[1].pos.z=1.;
        let cast=Input{slot:2,hold:true,..Default::default()};
        w.act(1,Cmd::Controls(cast));
        w.update(STEP);
        w.act(1,Cmd::Controls(Input::default()));
        w.update(STEP);
        assert!(w.p[0].float.is_none());
        for _ in 0..90{w.update(STEP);}
        w.act(1,Cmd::Controls(cast));
        w.act(2,Cmd::Controls(Input{hold:true,..Default::default()}));
        for _ in 0..50{w.update(STEP);}
        assert!(w.p[0].float.is_none());
        assert_eq!(w.p[1].kb,Vec3::ZERO);
        assert_eq!(w.p[1].hp,100);
    }

    #[test]
    fn late_look_or_slot_change_cannot_rewrite_an_attack() {
        let mut w=close_duel();
        w.act(1,Cmd::Controls(Input{attack:true,..Default::default()}));
        w.act(1,Cmd::Controls(Input{yaw:2.,slot:8,..Default::default()}));
        w.update(STEP);
        assert_eq!(w.p[1].hp,94);
        assert_eq!(w.p[0].slot,8);
        let mut w=close_duel();
        w.act(1,Cmd::Controls(Input{yaw:2.,attack:true,..Default::default()}));
        w.act(1,Cmd::Controls(Input::default()));
        w.update(STEP);
        assert_eq!(w.p[1].hp,100);
    }

    #[test]
    fn grounded_launch_samples_and_sprint_vector() {
        for sprint in [false,true] {
            let mut p=Hero::new(1,"Runner".into(),0);
            p.pos=Vec3::ZERO;
            p.hit(Vec3::X,6,sprint.then_some(Vec3::Z),false,Launch::Classic);
            for _ in 0..6{p.walk(STEP)}
            let displacement=if sprint{vec3(0.4,0.5,0.5)}else{vec3(0.4,0.4,0.)};
            assert!(p.pos.distance(displacement)<0.0001);
            for _ in 0..6{p.walk(STEP)}
            assert!((p.pos.x-0.4*1.546).abs()<0.0001);
            for _ in 0..108{p.walk(STEP)}
            assert_eq!(p.pos.y,0.);
            assert_eq!(p.impact_time,0.);
        }
    }

    #[test]
    fn full_draw_travel_and_grazing_contacts() {
        let mut w=lobby();
        w.pair(1,2,1);
        w.act(1,Cmd::Controls(Input{hold:true,..Default::default()}));
        for _ in 0..120{w.update(STEP)}
        w.act(1,Cmd::Controls(Input::default()));
        for _ in 0..6{w.update(STEP)}
        let arrow=&w.arrows[0];
        assert!((arrow.pos.z-(9.6-0.37-3.)).abs()<0.02);
        assert!((arrow.v.z+59.4).abs()<0.01);
        assert!(projectile_contact(vec3(-0.25,1.,0.45),vec3(0.25,1.,0.45),1.87));
        assert!(!projectile_contact(vec3(-0.25,1.9,0.45),vec3(0.25,1.9,0.45),1.87));
    }

    #[test]
    fn combo_needs_confirmed_hits_and_expires() {
        let mut w=close_duel();
        for hit in 1..=2 {
            w.p[0].input.attack=true;
            w.update(STEP);
            assert_eq!(w.p[0].combo,hit);
            w.p[0].input.attack=true;
            w.update(STEP);
            assert_eq!(w.p[0].combo,hit);
            for _ in 0..75{w.update(STEP)}
            w.p[1].pos=vec3(0.,0.,-2.6);
        }
        for _ in 0..240{w.update(STEP)}
        assert_eq!(w.p[0].combo,0);
    }

    #[test]
    fn counterhit_breaks_streak_and_held_jump_cannot_replace_launch() {
        let mut w=close_duel();
        w.p[0].input.attack=true;
        w.update(STEP);
        assert_eq!(w.p[0].combo,1);
        w.p[1].input.jump=true;
        w.p[1].input.attack=true;
        w.update(STEP);
        assert!((w.p[1].vel.y-LOW_IMPULSE).abs()<0.001);
        assert_eq!((w.p[0].combo,w.p[1].combo),(0,1));
    }

    #[test]
    fn measure_launch_profiles() {
        for mode in [Launch::Low,Launch::Classic] {
            for sprint in [false,true] {
                let mut p=Hero::new(1,"test".into(),0);
                p.pos=Vec3::ZERO;
                p.hit(Vec3::X,6,sprint.then_some(Vec3::X),false,mode);
                let mut peak=0f32;
                let mut ticks=0;
                for _ in 0..120 {
                    p.walk(STEP);
                    peak=peak.max(p.pos.y);
                    ticks+=1;
                    if p.pos.y==0. {break}
                }
                println!("{mode:?} sprint={sprint}: height {peak:.3}, airtime {:.3}, horizontal {:.3}",ticks as f32*STEP,p.pos.x);
                assert!(p.pos.x>1.);
                assert_eq!(p.pos.y,0.);
                if mode==Launch::Low {
                    assert!((0.24..0.29).contains(&peak) && ticks<=34);
                } else {assert!(peak>1.)}
            }
        }
    }

    #[test]
    fn low_lift_does_not_relaunch_falling_players() {
        let mut p=Hero::new(1,"test".into(),0);
        p.pos.y=0.83;
        p.vel.y=-2.5;
        p.hit(Vec3::X,6,Some(Vec3::X),false,Launch::Low);
        p.walk(STEP);
        assert!(p.pos.y<0.83 && p.kb.x>10.);
    }
}
