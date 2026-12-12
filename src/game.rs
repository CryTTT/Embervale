use macroquad::prelude::*;
use serde::{Serialize,Deserialize};
pub const MODES:[&str;3]=["Classic Duel","Bow Duel","Sword Duel"];
const MAX_HEROES:usize=32;
pub const STEP:f32=1.0/120.;
pub fn forward(y:f32)->Vec3{vec3(y.sin(),0.,-y.cos())}
pub fn look(y:f32,p:f32)->Vec3{forward(y)*p.cos()+Vec3::Y*p.sin()}
#[derive(Clone,Copy,Serialize,Deserialize,Default,Debug)]
pub struct Input{pub x:f32,pub z:f32,pub yaw:f32,pub pitch:f32,pub sprint:bool,pub shift:bool,pub jump:bool,pub attack:bool,pub hold:bool,pub slot:usize,pub drop:bool}
#[derive(Clone,Serialize,Deserialize,Debug)]
pub struct Hero{
 pub id:u32,pub name:String,pub skin:usize,pub pos:Vec3,pub vel:Vec3,pub kb:Vec3,pub yaw:f32,pub pitch:f32,pub hp:i32,pub gait:f32,pub attack:f32,pub flash:f32,pub charge:f32,pub blocking:bool,pub running:bool,pub spent:bool,pub low:f32,pub slot:usize,pub gear:[u8;9],pub input:Input,pub drop:Option<(Vec3,usize,u8,f32)>,pub crit:bool,
 pub enemy:u32,pub mode:usize,pub timer:f32,pub queue:bool,pub invite:u32,pub invite_t:f32,pub imode:usize,pub result:i8,pub bot:bool,
 #[serde(skip)] jump_pending:bool,
 #[serde(default)] pub rematch:bool
}
impl Hero{
 pub fn new(id:u32,name:String,skin:usize)->Self{
 let a=id as f32*2.4;
 Self{id,name,skin:skin%4,pos:forward(a)*3.8,vel:Vec3::ZERO,kb:Vec3::ZERO,yaw:a+std::f32::consts::PI,pitch:-0.06,hp:100,gait:0.,attack:0.,flash:0.,charge:0.,blocking:false,running:false,spent:false,low:0.,slot:0,gear:[0;9],input:Input{yaw:a+std::f32::consts::PI,..Default::default()},drop:None,crit:false,enemy:0,mode:0,timer:0.,queue:false,invite:0,invite_t:0.,imode:0,result:0,bot:false,jump_pending:false,rematch:false}
 }
 pub fn reset(&mut self){*self=Self::new(self.id,self.name.clone(),self.skin)}
 pub fn eye(&self)->Vec3{self.pos+Vec3::Y*(1.58-self.low)}
 pub fn weapon(&self)->u8{self.gear[self.slot]}
 pub fn walk(&mut self,dt:f32){
 let c=self.input;self.yaw=c.yaw;self.pitch=c.pitch;
 let grounded=self.pos.y<=0.001;
 if c.z<=0.||c.shift||self.blocking||self.charge>0.{self.running=false;self.spent=false}
 else if c.sprint&&!self.spent{self.running=true}
 self.low+=((if c.shift{0.24}else{0.})-self.low)*(1.-(-18.*dt).exp());
 let factor=if c.shift{1.42}else if self.blocking||self.charge>0.{1.22}else if self.running{5.8}else{4.32};
 let want=(forward(c.yaw)*c.z+forward(c.yaw+1.570796)*c.x).clamp_length_max(1.)*factor;
 let rate=if grounded{if want.length()<0.1{21.}else{15.}}else{3.8};
 let b=1.-(-rate*dt).exp();
 self.vel.x+=(want.x-self.vel.x)*b;self.vel.z+=(want.z-self.vel.z)*b;
 let jump=std::mem::take(&mut self.jump_pending)||c.jump;
 if grounded&&jump{self.vel.y=8.8;if self.running{self.kb+=forward(c.yaw)*2.4}}
 let before=self.pos; self.vel.y-=31.*dt;self.pos+=(self.vel+self.kb)*dt;self.kb*=(-dt*(if grounded{11.}else{5.5})).exp();
 if self.pos.y<0.{self.pos.y=0.;self.vel.y=0.}
 self.pos.x=self.pos.x.clamp(-9.7,9.7);self.pos.z=self.pos.z.clamp(-9.7,9.7);
 if self.pos.x==before.x {self.vel.x=0.} if self.pos.z==before.z {self.vel.z=0.}
 self.gait+=(self.pos-before).xz().length().min(self.vel.xz().length()*dt)*2.9;
 }
 pub fn hit(&mut self,dir:Vec3,dmg:i32,strong:bool,critical:bool){
 if self.flash>0.{return}
 self.hp=(self.hp-if self.blocking{(dmg+1)/2}else{dmg}).max(0);self.crit=critical;
 self.flash=0.49;self.kb=self.kb*0.45+dir*(if strong{11.}else{6.2});self.vel.y=4.7;
 }
}
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Bolt{pub pos:Vec3,pub v:Vec3,pub owner:u32,pub target:u32,pub dmg:i32}
#[derive(Serialize,Deserialize,Clone,Default,Debug)]
pub struct World{pub p:Vec<Hero>,pub arrows:Vec<Bolt>,pub chat:Vec<String>,pub time:f32}
#[derive(Serialize,Deserialize,Clone,Debug)]
pub enum Cmd{Join(String,usize),Controls(Input),Talk(String),Queue(usize),Cancel,Duel(u32,usize),Accept,Decline,Leave,Bot(usize),Rematch}
impl World{
 pub fn get(&self,id:u32)->Option<&Hero>{self.p.iter().find(|p|p.id==id)}
 pub fn at(&self,id:u32)->Option<usize>{self.p.iter().position(|p|p.id==id)}
 fn pair(&mut self,x:u32,y:u32,m:usize){
 if x==y||m>2||![x,y].iter().all(|id|self.get(*id).is_some_and(|p|p.enemy==0)){return}
 for p in &mut self.p{if p.id==x||p.id==y{
 let bot=p.bot;p.reset();p.bot=bot;p.enemy=if p.id==x{y}else{x};p.mode=m;p.timer=93.;
 p.pos=vec3(0.,0.,if p.id==x{6.3}else{-6.3});p.yaw=if p.id==x{0.}else{std::f32::consts::PI};p.pitch=-0.04;
 p.input=Input{yaw:p.yaw,pitch:p.pitch,..Default::default()};p.gear[0]=if m==1{2}else{1};if m==0{p.gear[1]=2}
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
 let p=&mut self.p[i];c.x=c.x.clamp(-1.,1.);c.z=c.z.clamp(-1.,1.);c.pitch=c.pitch.clamp(-1.44,1.44);c.slot=c.slot.min(8);c.yaw%=6.2831855;
 p.jump_pending|=c.jump;
 c.attack|=p.input.attack;c.drop|=p.input.drop;p.input=c;
 }
 Cmd::Talk(s)=>{
 let txt:String=s.trim().chars().filter(|ch|!ch.is_control()).take(100).collect();
 if !txt.is_empty(){self.chat.push(format!("{}  {}",self.p[i].name,txt));if self.chat.len()>12{self.chat.remove(0);}}
 }
 Cmd::Leave=>{
 if let Some(j)=self.at(target){if self.p[j].enemy==id && self.p[j].result==0{self.p[j].result=1;self.p[j].timer=0.;}}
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
 Cmd::Cancel=>self.p[i].queue=false,
 Cmd::Queue(m) if m<3=>{
 if let Some(j)=self.p.iter().find(|p|p.id!=id&&p.queue&&p.mode==m){self.pair(id,j.id,m)}
 else{self.p[i].mode=m;self.p[i].queue=true}
 }
 Cmd::Duel(j,m) if id!=j&&m<3=>if let Some(q)=self.p.iter_mut().find(|p|p.id==j&&p.enemy==0&&p.invite==0){q.invite=id;q.invite_t=25.;q.imode=m},
 Cmd::Accept=>{let p=&self.p[i];self.pair(id,p.invite,p.imode)},
 Cmd::Decline=>self.p[i].invite=0,
 Cmd::Bot(m) if m<3&&self.p.len()<MAX_HEROES=>{
 let mut rival=Hero::new(1000000+id,"Ember Bot".into(),(self.p[i].skin+1)%4);rival.bot=true;
 let y=rival.id;self.p.push(rival);self.pair(id,y,m)
 }
 _=>{}
 }}
 pub fn update(&mut self,dt:f32){
 self.time+=dt;
 let mut hits=Vec::new();
 // Decide bot input from the same starting positions, then move both players
 // before testing contact or reach. Client join order must not affect trades.
 let mut starts=[Vec3::ZERO;MAX_HEROES];
 for (pos,p) in starts.iter_mut().zip(&self.p){*pos=p.pos}
 let mut swings=Vec::new();
 for i in 0..self.p.len(){
 let enemy=self.p[i].enemy;let other=self.at(enemy).map(|j|starts[j]);
 let p=&mut self.p[i];
 if p.invite>0{p.invite_t-=dt;if p.invite_t<=0.{p.invite=0}}
 if p.result!=0{continue}
 if enemy==0{p.walk(dt);p.input.attack=false;p.input.drop=false;continue}
 let Some(q)=other else{continue};
 p.timer=(p.timer-dt).max(0.);if p.timer>90.{p.input.attack=false;p.input.drop=false;p.jump_pending=false;continue}
 p.attack=(p.attack-dt).max(0.);p.flash=(p.flash-dt).max(0.);
 let off=q-p.pos;let dist=off.xz().length();let t=90.-p.timer;
 if p.bot{
 let bow=p.mode==1||(p.mode==0&&dist>6.4);
 let target=off.x.atan2(-off.z);let delta=target-p.yaw;p.yaw+=delta.sin().atan2(delta.cos())*(dt*9.).min(1.);
 p.input=Input{yaw:p.yaw+(t*3.7).sin()*0.052,pitch:((off.y-0.45)/dist.max(1.)).atan()+if bow{dist*0.009}else{0.},
 x:(t*2.).sin()*if bow{0.64}else{0.19},z:if bow{if dist<5.{-0.54}else if dist>12.{0.62}else{0.}}else if dist>2.25{0.82}else{0.},
 attack:!bow&&t%1.16<0.2,hold:if bow{t%2.25<1.2}else{t%4.7>4.3},slot:if bow&&p.mode==0{1}else{0},..Default::default()};
 }
 let c=p.input;p.input.attack=false;p.input.drop=false;p.slot=c.slot;
 let dir=forward(c.yaw);
 if let Some((at,slot,w,when))=p.drop{if self.time>when&&p.pos.distance(at)<1.25{p.gear[slot]=w;p.drop=None}}
 if c.drop&&p.drop.is_none()&&p.weapon()>0{let mut at=p.pos+dir*1.8;at.y=0.;at=at.clamp(Vec3::splat(-9.6),Vec3::splat(9.6));p.drop=Some((at,p.slot,p.weapon(),self.time+0.65));p.gear[p.slot]=0;}
 p.blocking=p.weapon()==1&&c.hold;
 if p.weapon()!=2{p.charge=0.}
 if p.weapon()==2&&c.hold{p.charge=(p.charge+dt).min(1.)}
 else if p.charge>0.{
 let power=p.charge*(p.charge+2.)/3.;if power>0.1{
 let aim=look(c.yaw,c.pitch);self.arrows.push(Bolt{pos:p.eye()+aim*0.37,v:aim*power*29.,owner:p.id,target:enemy,dmg:(29.*power).ceil() as i32});}
 p.charge=0.
 }
 p.walk(dt);
 if c.attack&&p.charge==0.{p.attack=0.22;swings.push(i)}
 }

 for i in 0..self.p.len() {
     let p=&self.p[i];
     if p.enemy==0 || p.id>p.enemy || p.result!=0 || p.timer>90. {continue}
     let Some(j)=self.at(p.enemy) else {continue};
     let offset=(self.p[j].pos-p.pos).xz();
     let distance=offset.length();
     if distance>=0.82 {continue}
     let axis=offset.try_normalize().unwrap_or(Vec2::X);
     let push=vec3(axis.x,0.,axis.y)*(0.82-distance)*0.5;
     for (k,delta) in [(i,-push),(j,push)] {
         let pos=&mut self.p[k].pos;
         pos.x=(pos.x+delta.x).clamp(-9.7,9.7);
         pos.z=(pos.z+delta.z).clamp(-9.7,9.7);
     }
 }
 for i in swings {
     let p=&self.p[i];
     let Some(q)=self.get(p.enemy) else {continue};
     let dir=forward(p.yaw);
     let off=q.pos-p.pos;
     let along=off.dot(dir);
     let h=p.eye().y+along*p.pitch.tan()-q.pos.y;
     if q.flash>0. || along<=0. || along/p.pitch.cos()>=3.34
         || off.dot(vec3(-dir.z,0.,dir.x)).abs()>=0.46 || !(0.0..=1.85-q.low).contains(&h) {continue}
     let crit=p.vel.y<0. && p.pos.y>0.;
     let dmg=if p.weapon()==1{18}else{4};
     hits.push((q.id,dir,if crit{dmg*3/2}else{dmg},p.running,crit));
     if p.running {
         let p=&mut self.p[i];
         p.running=false;p.spent=true;p.vel.x*=0.62;p.vel.z*=0.62;
     }
 }
 let ps=&self.p;
 self.arrows.retain_mut(|b|{
 b.pos+=b.v*dt;b.v.y-=14.*dt;
 if let Some(p)=ps.iter().find(|p|p.id==b.target&&p.result==0){
 let o=b.pos-p.pos;
 if o.xz().length()<0.46&&o.y>=0.&&o.y<=1.87-p.low{
 hits.push((p.id,b.v.xz().normalize_or_zero().extend(0.).xzy(),b.dmg,false,false));return false}
 }else{return false}
 b.pos.y>0.&&b.pos.y<40.&&b.pos.x.abs()<11.&&b.pos.z.abs()<11.
 });
 for (id,d,n,s,c) in hits{if let Some(j)=self.at(id){self.p[j].hit(d,n,s,c)}}
 for i in 0..self.p.len(){
 let a=&self.p[i];if a.enemy==0||a.result!=0{continue}
 if let Some(j)=self.at(a.enemy){let b=&self.p[j];if a.timer<=0.||a.hp==0||b.hp==0{
 let r=if a.hp==b.hp{2}else if a.hp>b.hp{1}else{-1};self.p[i].result=r;self.p[j].result=if r==2{2}else{-r}
 }}}
 }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        p.pos = vec3(0., 0., -9.7);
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
        p.hit(Vec3::X, 18, false, false);
        p.hit(Vec3::X, 18, false, false);
        assert_eq!(p.hp, 91);
    }

    #[test]
    fn charged_shot_reaches_opponent() {
        let mut w = lobby();
        w.pair(1, 2, 1);
        w.act(1, Cmd::Controls(Input { hold: true, pitch: 0.075, ..Default::default() }));
        for _ in 0..500 { w.update(STEP); }
        w.act(1, Cmd::Controls(Input { pitch: 0.075, ..Default::default() }));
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
                p.pos.z = p.pos.z.signum() * 1.68;
                p.vel = forward(p.yaw) * 4.;
                p.timer = 80.;
                p.hp = 18;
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
            p.timer = 70.;
            p.pos = vec3(9.7, 0., 9.7);
        }
        for _ in 0..20 { w.update(STEP); }
        let (a,b) = (w.p[0].pos,w.p[1].pos);
        assert!(a.distance(b) > 0.81);
        assert!(a.max_element() <= 9.7 && b.max_element() <= 9.7);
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
            assert!(!p.rematch && p.timer > 90.);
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
}
