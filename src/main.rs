#![cfg_attr(target_os="windows",windows_subsystem="windows")]
mod hotbar;
mod build;
mod platforms;
mod online;mod brand;mod aim;mod playtest;mod settings;mod horizon;mod course;mod audio;mod game;mod net;mod graphics;mod ui;
use macroquad::prelude::*;
use macroquad::camera::Camera;
use bevy::prelude::{App,Plugin,Update,IntoSystemConfigs,NonSendMut,Commands,Entity,Component,Query};
use game::*;
use ui::{Ui,CREAM,GOLD,NIGHT,BLUE};
use graphics::{Graphics,color};
use KeyCode as K;
const KEYS:[K;9]=[K::Key1,K::Key2,K::Key3,K::Key4,K::Key5,K::Key6,K::Key7,K::Key8,K::Key9];
#[derive(PartialEq,Clone,Copy)]
enum Panel{Home,None,Help,Name,Connect,Lan,Share,Wait,Pause,Chat,Inventory,Players}
struct Client{
 sandbox:build::Sandbox,
 in_build:bool,
 local_slot:usize,
 motion_review:bool,
 picked:Option<usize>,
 ui:Ui,gfx:Graphics,horizon:horizon::Horizon,actual:World,visible:World,id:u32,net:Option<net::Link>,host:Option<net::Host>,panel:Panel,mode:usize,view:u8,name:String,skin:usize,addr:String,buf:String,error:String,toast:String,until:f64,
 controls:Input,autorun:bool,full:bool,grab:bool,mouse:aim::Mouse,quit:bool,acc:f32,dt:f32,next_send:f64,prev_enemy:u32,prev_spawn:u32,last_w:f64,fov:f32,smoke:bool,playtest:bool,smoke_frame:u32,settings:settings::Settings,dragging:bool,local_swing:f32,silent:bool,audio_events:Vec<audio::Cue>,just_chat:bool,server_ip:String
}
impl Client{
 fn enter_build(&mut self){
     self.solo(false);
     self.in_build=true;
     if self.smoke{self.sandbox=build::Sandbox::default()}else{self.sandbox.open_local()}
     if self.view==2 { self.view=0; }
     self.return_to_island();
 }
 fn return_to_island(&mut self){
     if let Some(i)=self.actual.at(self.id){
         let h=&mut self.actual.p[i];
         self.sandbox.spawn(h);
         self.controls=h.input;
         self.autorun=false;
         self.mouse.reset();
         self.last_w=-1.;
         self.panel=Panel::None;
     }
 }
 fn new()->Self{
 let ui=Ui::new();let gfx=Graphics::new(ui::image(include_bytes!("../assets/keep/stone_floor.png")));
 Self{sandbox:build::Sandbox::default(),in_build:false,local_slot:0,motion_review:false,picked:None,ui,gfx,horizon:horizon::Horizon::new(),actual:World::default(),visible:World::default(),id:1,net:None,host:None,panel:Panel::Home,mode:0,view:0,name:"Rowan".into(),skin:0,addr:"127.0.0.1".into(),buf:String::new(),error:String::new(),toast:String::new(),until:0.,controls:Input::default(),autorun:false,full:false,grab:false,mouse:aim::Mouse::default(),quit:false,acc:0.,dt:0.,next_send:0.,prev_enemy:u32::MAX,prev_spawn:0,last_w:-1.,fov:0.,smoke:false,playtest:false,smoke_frame:0,settings:settings::Settings::default(),dragging:false,local_swing:0.,silent:false,audio_events:Vec::with_capacity(8),just_chat:false,server_ip:String::new()}
 }
 fn tell(&mut self,s:&str){self.toast=s.into();self.until=get_time()+3.}
 fn cmd(&mut self,cmd:Cmd){
 if matches!(&cmd,Cmd::Course|Cmd::Checkpoint|Cmd::Practice(..)|Cmd::Accept|Cmd::Leave|Cmd::Rematch){
     self.autorun=false;
     self.controls=Input{yaw:self.controls.yaw,pitch:self.controls.pitch,..Default::default()};
 }
 if let Some(link)=&self.net{link.send(cmd);}else{self.actual.act(self.id,cmd)}
 }
 fn home(&mut self){
 self.net=None;self.host=None;self.in_build=false;self.buf.clear();self.server_ip.clear();self.next_send=0.;
 self.actual=World::default();self.visible=World::default();self.panel=Panel::Home;self.prev_enemy=u32::MAX;self.error.clear();self.controls=Input::default();self.autorun=false;self.until=0.;
 }
 fn solo(&mut self,duel:bool){self.home();self.actual.launch=self.settings.launch;self.actual.time=if self.smoke{0.076}else{get_time() as f32};self.id=1;self.panel=Panel::None;self.cmd(Cmd::Join(self.name.clone(),self.skin));if duel{self.cmd(Cmd::Practice(self.mode,self.settings.difficulty))}}
 fn direct(&mut self,host:bool){
 self.home();
 if host{
 self.server_ip=std::net::UdpSocket::bind("0.0.0.0:0").ok().and_then(|sock|{
 sock.connect("192.0.2.1:9").ok()?;Some(sock.local_addr().ok()?.ip().to_string())
 }).unwrap_or_else(||"localhost".into());
 match net::host(net::PORT,self.settings.launch){Ok((_,tx))=>self.host=Some(tx),Err(_)=>{self.error="Port 39815 is already in use".into();return}}}
 self.net=Some(net::connect(if host{"127.0.0.1".to_string()}else{self.addr.clone()},self.name.clone(),self.skin));self.panel=Panel::Wait;
 }
 fn fullscreen(&mut self){self.full=!self.full;self.mouse.reset();set_fullscreen(self.full)}
 fn capture(&mut self){
 let turn=!self.smoke&&self.panel==Panel::None&&self.actual.get(self.id).is_some_and(|p|p.result==0&&p.invite==0);
 if self.grab!=turn{self.grab=turn;set_cursor_grab(turn);show_mouse(!turn);self.mouse.reset();}
 }
 fn text_entry(&mut self,limit:usize){
 while let Some(ch)=get_char_pressed(){if !ch.is_control()&&self.buf.chars().count()<limit{self.buf.push(ch)}}
 if is_key_pressed(K::Backspace){self.buf.pop();}
 }
 fn challenge(&mut self,id:u32){self.cmd(Cmd::Duel(id,self.mode));self.tell("Challenge sent");self.panel=Panel::None}
 fn queue(&mut self){
 if self.net.is_none(){self.cmd(Cmd::Practice(self.mode,self.settings.difficulty))}
 else if self.actual.get(self.id).is_some_and(|p|p.queue){self.cmd(Cmd::Cancel)}
 else{self.cmd(Cmd::Queue(self.mode))}
 self.panel=Panel::None;
 }
}
fn forward_axis(w:bool,s:bool,autorun:bool)->f32 {
    if w||s { (w as i8 - s as i8) as f32 } else { autorun as u8 as f32 }
}
#[test]
fn manual_movement_overrides_run_until_both_keys_are_up(){
    assert_eq!(forward_axis(false,false,true),1.);
    assert_eq!(forward_axis(false,false,false),0.);
    for run in [false,true] {
        assert_eq!(forward_axis(true,true,run),0.);
        assert_eq!(forward_axis(false,true,run),-1.);
        assert_eq!(forward_axis(true,false,run),1.);
    }
}
fn input(mut state:NonSendMut<Client>){
 let s=&mut *state;
 s.dt=if s.smoke{1./60.}else{get_frame_time().clamp(0.0001,0.1)};s.ui.resize();
 if s.in_build && s.panel==Panel::None{s.sandbox.tick(s.dt);}
 if s.motion_review{playtest::motion_review(s);return}
 if s.playtest{playtest::drive(s);return}
 if s.dragging && (!matches!(s.panel,Panel::Help|Panel::Pause)||is_key_pressed(K::Escape)) {
     s.dragging=false;
     if !s.smoke {s.settings.save()}
 }
 s.just_chat=false;
 if is_key_pressed(K::B)&&matches!(s.panel,Panel::None|Panel::Home){s.silent=!s.silent;if !s.silent{audio::cue(0)}s.tell(if s.silent{"Sound off"}else{"Sound on"})}
 if is_key_pressed(K::F11){s.fullscreen()}
 if is_key_pressed(K::Z) && matches!(s.panel,Panel::Home|Panel::Help|Panel::None|Panel::Pause)
     && s.actual.get(s.id).is_none_or(|p|p.invite==0 && p.result==0) {
     s.settings.toggle_sprint(s.smoke);
     if s.panel==Panel::None{s.tell(if s.settings.auto_sprint{"Auto-sprint on"}else{"Auto-sprint off"})}
 }
 if let Some(l)=&s.net{
 let mut err=None;
 if let Some(msg)=l.poll(){match msg{Ok((id,w))=>{s.actual=w;s.id=id;if s.panel==Panel::Wait{s.panel=Panel::None}},Err(e)=>err=Some(e)}}
 if let Some(e)=err{s.home();s.error=e;return}
 }
 if s.panel==Panel::Wait&&is_key_pressed(K::Escape){s.home();return}
 let Some(me)=s.actual.get(s.id).cloned()else{s.capture();return};
 let restart=me.result==0 && s.visible.get(s.id).is_some_and(|p|p.result!=0);
 let relocated=s.prev_spawn!=me.respawns;
 if me.enemy!=s.prev_enemy || restart || relocated{
 let joining=s.prev_enemy==u32::MAX;
 s.autorun=false;
 s.until=0.;
 s.controls=Input{yaw:me.yaw,pitch:me.pitch,..Default::default()};s.prev_enemy=me.enemy;s.prev_spawn=me.respawns;
 if let Some(i)=me.course {
     let (yaw,pitch)=course::facing(i);
     s.controls.yaw=yaw;s.controls.pitch=pitch;
 }else if relocated && me.enemy==0 && !s.in_build{
     s.controls.yaw=me.id as f32*2.4+std::f32::consts::PI;s.controls.pitch=-0.06;
 }
 s.panel=if me.enemy==0 && me.result==0 && s.host.as_ref().is_some_and(net::Host::is_online)
     &&joining {Panel::Share}else{Panel::None};
 s.mode=if me.enemy!=0{me.mode}else{s.mode};s.mouse.reset();s.acc=0.;s.fov=0.;s.last_w=-1.;s.local_swing=0.;
 }
 if me.result!=0{s.panel=Panel::None}
 if is_key_pressed(K::Escape)&&me.result==0{
 if me.invite!=0{s.cmd(Cmd::Decline)}
 else if s.panel==Panel::None{s.panel=Panel::Pause}else{s.panel=Panel::None}
 }
 if matches!(s.panel,Panel::None|Panel::Pause)&&me.invite==0&&me.result==0&&is_key_pressed(K::N){
     s.autorun=!s.autorun;
     if s.panel==Panel::None{s.tell(if s.autorun{"Auto-run on"}else{"Auto-run off"})}
 }
 if s.panel==Panel::None&&me.invite==0&&me.result==0{
 if s.in_build&&is_key_pressed(K::C){s.return_to_island();return}
 else if s.in_build&&(is_key_pressed(K::U)||is_key_pressed(K::Y)){
     if let Some(i)=s.actual.at(s.id){s.sandbox.edit_history(&mut s.actual.p[i],is_key_pressed(K::Y))}
 }
 else if !s.in_build&&(is_key_pressed(K::T)||is_key_pressed(K::Enter)){s.buf.clear();clear_input_queue();s.panel=Panel::Chat;s.just_chat=true}
 else if is_key_pressed(K::E){s.picked=None;s.panel=Panel::Inventory}
 else if me.enemy==0&&s.hosting_room()&&is_key_pressed(K::I){s.panel=Panel::Share;s.until=0.}
 else if !s.in_build&&me.enemy==0&&is_key_pressed(K::P){s.panel=Panel::Players}
 else if !s.in_build&&me.enemy==0&&is_key_pressed(K::F){
 let nearest=s.actual.p.iter().filter(|p|p.id!=s.id&&p.enemy==0&&p.pos.distance(me.pos)<4.).min_by(|a,b|a.pos.distance(me.pos).total_cmp(&b.pos.distance(me.pos)));
 if let Some(p)=nearest{s.challenge(p.id)}else{s.panel=Panel::Players}
 }
 else if me.enemy==0&&is_key_pressed(K::G)&&!s.in_build{s.cmd(Cmd::Course);return}
 else if me.course.is_some()&&is_key_pressed(K::C){s.cmd(Cmd::Checkpoint);return}
 else if !s.in_build&&me.enemy==0&&is_key_pressed(K::R){s.queue();return}
 else if !s.in_build&&me.enemy==0&&is_key_pressed(K::M)&&!me.queue{s.mode=(s.mode+1)%3}
 if is_key_pressed(K::Minus)||is_key_pressed(K::Equal){
     s.settings.set_percent(s.settings.view().percent+if is_key_pressed(K::Equal){1.}else{-1.});
     if !s.smoke{s.settings.save()}
     s.tell(&format!("Mouse sensitivity   {:.1}%",s.settings.view().percent));
 }
 if is_key_pressed(K::F5)||is_key_pressed(K::V){s.view=(s.view+1)%if s.in_build{2}else{3};s.tell(["First person","Third person","Front view"][s.view as usize])}
 }else if s.panel==Panel::Inventory&&is_key_pressed(K::E){s.panel=Panel::None}
 s.capture();
 let c=&mut s.controls;
 c.x=0.;c.z=0.;c.sprint=false;c.shift=false;c.hold=false;
 if s.smoke {
     let frame=s.smoke_frame;
     if (100..=108).contains(&frame){c.pitch=0.63;c.yaw=-0.45;}
     if (109..=123).contains(&frame){c.slot=2;c.pitch=0.;c.yaw=0.;}
     c.z=if (7..=58).contains(&frame){1.}else{0.};
     c.sprint=true;
     c.jump=frame==25;
     if frame>=148{
         c.sprint=false;
         c.z=if (152..=171).contains(&frame){1.}else{0.};
     }
     c.attack=matches!(frame,60|148|181);
     if frame>=195{c.z=0.;c.sprint=false;if !s.in_build{c.pitch=-0.26;}}
     c.hold=(73..83).contains(&frame)||frame==110;
     return
 }
 if s.in_build && matches!(s.panel,Panel::None|Panel::Inventory) {
     s.sandbox.select(&KEYS);
 }
 if s.grab{
 let view=s.settings.view();
 let mut delta=s.mouse.read();
 if view.inverted {delta.y=-delta.y;}
 let axis=|a,b|is_key_down(a) as i32 as f32-is_key_down(b) as i32 as f32;
 let keyboard=vec2(axis(K::Right,K::Left)*2.5,axis(K::Up,K::Down)*1.92);
 aim::turn(c,delta,view.radians_per_count(),keyboard*s.dt);
 c.z=forward_axis(is_key_down(K::W),is_key_down(K::S),s.autorun);c.x=axis(K::D,K::A);
 if is_key_pressed(K::W){c.tapped=get_time()-s.last_w<0.35;s.last_w=if c.tapped{-1.}else{get_time()}}
 c.shift=is_key_down(K::LeftShift);
 c.sprint=c.z>=0.8 && !c.shift && (s.settings.auto_sprint || s.autorun
     || is_key_down(K::LeftControl) || (view.sprint_j&&is_key_down(K::J)));
 c.jump|=is_key_pressed(K::Space)||is_key_down(K::Space);c.attack|=is_mouse_button_pressed(MouseButton::Left)||(!view.sprint_j&&is_key_pressed(K::J));
 c.hold=is_mouse_button_down(MouseButton::Right)||is_key_down(K::K);c.drop|=is_key_pressed(K::Q);
 if me.enemy!=0 {
 for (j,key) in KEYS.iter().enumerate(){if is_key_pressed(*key){c.slot=s.settings.hotbars.slot(me.mode,j)}}
 let wheel=mouse_wheel().1;if wheel.abs()>0.01{c.slot=s.settings.hotbars.scroll(&me,c.slot,wheel)}
 }
 }
 if s.in_build {
     c.attack=false;c.hold=false;c.drop=false;
     if s.grab {
         if let Some(i)=s.actual.at(s.id){
             let h=&mut s.actual.p[i];
             // Start the ray at the same sub-tick eye that drew the last preview.
             let eye=s.visible.get(s.id).filter(|v|v.build_mode && v.pos.distance(h.pos)<0.15)
                 .map_or_else(||h.eye(),Hero::eye);
             if let Some(effect)=s.sandbox.input(h,eye,*c){
                 if !s.silent{audio::play(effect)}
             }
         }
     } else {s.sandbox.cancel_action();}
 }
}
fn simulation(mut state:NonSendMut<Client>){
 let s=&mut *state;if s.actual.get(s.id).is_none(){return}
 // A local command can replace the hero during input. Do not send the
 // previous plaza's movement or camera to a fresh spawn for one frame.
 if s.actual.get(s.id).is_some_and(|p|p.enemy!=s.prev_enemy || p.respawns!=s.prev_spawn) && !s.playtest {return}
 s.local_swing=(s.local_swing-s.dt).max(0.);
 if s.local_slot!=s.controls.slot {s.local_slot=s.controls.slot;s.local_swing=0.;}
 if let Some(me)=s.actual.get(s.id) {
     let sword=me.gear[s.controls.slot]==1 || me.enemy==0;
     if s.controls.attack && s.local_swing<=0.11 && sword && !(me.blocking&&s.controls.hold) {
         s.local_swing=0.22
     }
 }
 let edge=s.actual.get(s.id).is_some_and(|p|p.enemy!=0 && p.input.slot!=s.controls.slot) || [K::W,K::S,K::A,K::D,K::LeftControl,K::J,K::LeftShift,K::Space,K::N,K::Z].into_iter()
     .any(|k|is_key_pressed(k)||is_key_released(k))
     ||is_mouse_button_pressed(MouseButton::Right)||is_mouse_button_released(MouseButton::Right);
 let send=s.net.is_none()||get_time()>=s.next_send||s.controls.attack||s.controls.drop||edge;
 if send{
 s.cmd(Cmd::Controls(s.controls));s.next_send=get_time()+0.014;
 s.controls.attack=false;s.controls.drop=false;s.controls.jump=false;s.controls.tapped=false;
 }
 if s.net.is_none()&&s.panel!=Panel::Pause{
 s.acc+=s.dt;while s.acc>=STEP{s.actual.update(STEP);s.acc-=STEP}
 }
 if !s.silent&&(!s.smoke||s.playtest){
    audio::collect(&s.actual,&s.visible,s.id,&mut s.audio_events);
    if !s.smoke{for &cue in &s.audio_events{audio::play(cue)}}
 }
 let view=s.settings.view();
 let goal=s.actual.get(s.id).map_or(0.,|p|view.fov_offset(p.running,p.charge));
 if view.dynamic {s.fov+=(goal-s.fov)*(1.-(-13.86*s.dt).exp());}else{s.fov=0.;}
}
#[derive(Component)]
struct Avatar {id:u32,enemy:u32,draw:Hero}
fn sync(mut commands:Commands,client:bevy::prelude::NonSend<Client>,mut entities:Query<(Entity,&mut Avatar)>){
 let w=&client.actual;
 for (e,a) in &mut entities{if w.get(a.id).is_none(){commands.entity(e).despawn()}}
 for p in &w.p{
 if !entities.iter().any(|(_,a)|a.id==p.id){commands.spawn(Avatar{id:p.id,enemy:p.enemy,draw:p.clone()});}
 }
}
fn motion(mut state:NonSendMut<Client>,mut entities:Query<&mut Avatar>){
 let s=&mut *state;
 s.visible.p.clear();s.visible.arrows.clone_from(&s.actual.arrows);
 for mut a in &mut entities{
 let Some(p)=s.actual.get(a.id)else{continue};
 let me=a.id==s.id;let dt=s.dt;
 let mut next=p.clone();
 if p.respawns==a.draw.respawns&&p.enemy==a.enemy&&p.result==a.draw.result&&p.pos.distance(a.draw.pos)<3.{
 let old=&a.draw;
 if s.net.is_some(){
 // Predict one render interval with the same acceleration and air control as the host.
 // Keep combat, damage and the final position authoritative on the server.
 let prediction=if p.flash>old.flash || (p.impact_time>0. && old.impact_time<=0.) {
     // Start from the server launch velocity, never blend it with a stale jump.
     p.pos
 }else if me && p.result==0 {
     let mut predicted=old.clone();
     predicted.input=s.controls;
     predicted.walk(dt);
     next.vel=predicted.vel.lerp(p.vel,1.-(-dt*12.).exp());
     predicted.pos
 }else{old.pos+(p.vel+p.kb)*dt};
 let smooth=1.-(-dt*if me{24.}else{18.}).exp();
 next.pos=prediction.lerp(p.pos,smooth);
 if let Some(deck)=p.course {
     // The prediction of a moving client may be on the other side of
     // a landing edge. Do not blend it through the server's solid deck.
     if p.course!=old.course || (p.on_course_ground(deck) && !course::deck(deck).overlaps(next.pos)) {
         next.pos=p.pos;
         next.vel=p.vel;
     }else if p.on_course_ground(deck) && next.pos.y<p.pos.y {next.pos.y=p.pos.y;}
 }
 next.gait=old.gait+(p.gait-old.gait)*(1.-(-dt*18.).exp());
 next.low=old.low+(p.low-old.low)*smooth;
 let diff=p.yaw-old.yaw;
 next.yaw=old.yaw+diff.sin().atan2(diff.cos())*smooth;
 }else if s.acc>0.00001 && p.result==0 && s.panel!=Panel::Pause {
     // The local simulation already resolved contact. Advance only the fraction
     // left over by the fixed clock, with no follow-camera delay or second hit.
     let mut predicted=p.clone();
     if me{predicted.input=s.controls;}
     predicted.input.jump=false;
     predicted.walk(s.acc);
     if predicted.respawns==p.respawns {
         next.pos=predicted.pos;next.low=predicted.low;next.gait=predicted.gait;
         next.course=predicted.course;
         next.checkpoint=predicted.checkpoint;
     }
 }
 }
 if me && p.respawns==a.draw.respawns{next.yaw=s.controls.yaw;next.pitch=s.controls.pitch}
 if me && s.net.is_some() && p.result==0 {
     next.slot=s.controls.slot;
     // Predict only local sword clicks. A cast is an authoritative event
     // and must survive both slot prediction and a simultaneous launch.
     next.attack=if next.weapon()==1||p.enemy==0{s.local_swing}
         else if next.slot==p.slot{p.attack}else{0.};
 }
 a.enemy=p.enemy;a.draw=next.clone();if next.result!=0 || (s.net.is_none() && s.panel==Panel::Pause){next.vel=Vec3::ZERO}
 s.visible.p.push(next)
 }
}

fn render(mut state:NonSendMut<Client>){
 let s=&mut *state;clear_background(color(0x77c7ed));
 let w=screen_width();let h=screen_height();let now=if s.smoke{s.smoke_frame as f64/60.}else{get_time()};
 if s.actual.get(s.id).is_none(){
 s.gfx.showcase(s.skin,s.mode,now as f32);
 let before=s.panel;
 let event=s.ui.menu(&s.name,s.skin,&mut s.mode,s.settings.difficulty,s.settings.launch,before==Panel::Home);
 if before==Panel::Home{s.settings.sprint_button(&s.ui,993.,594.,245.,s.smoke)}
 if event!=0&&!s.silent{audio::cue(0)}
 match event{
 1=>s.solo(true),2=>s.solo(false),3=>s.host_room(),18=>s.enter_build(),4|17=>{s.panel=if event==4{Panel::Connect}else{Panel::Lan};s.buf.clear();s.error.clear();clear_input_queue()},
 5=>s.fullscreen(),6=>s.skin=(s.skin+2)%3,7=>{s.panel=Panel::Name;s.buf.clear();clear_input_queue()},8=>s.skin=(s.skin+1)%3,
 9=>s.panel=Panel::Help,10=>s.quit=true,11=>{s.solo(false);s.cmd(Cmd::Course)},
 12..=15=>{s.settings.difficulty=Difficulty::ALL[(event-12) as usize];if !s.smoke{s.settings.save()}},
 16=>{s.settings.launch=if s.settings.launch==Launch::Low{Launch::Classic}else{Launch::Low};if !s.smoke{s.settings.save()}},_=>{}
 }
 if before==Panel::Home && !s.error.is_empty(){s.ui.frame(480.,91.,754.,54.,NIGHT,GOLD);s.ui.label(&s.error,857.,117.,21.,CREAM)}
 if before==Panel::Home{return}
 if is_key_pressed(K::Escape){s.home();return}
 s.ui.fade();
 if before==Panel::Help{
 let u=&s.ui;
 u.frame(315.,18.,650.,684.,NIGHT,GOLD);u.label("Controls",640.,58.,42.,GOLD);
 s.settings.camera(u,360.,78.,&mut s.dragging,s.smoke);
 u.text("Knockback",360.,272.,21.,CREAM,false);
 if u.button("Low lift",560.,253.,166.,38.,s.settings.launch==Launch::Low) {
     s.settings.launch=Launch::Low;if !s.smoke{s.settings.save()}
 }
 if u.button("Classic 1.8",738.,253.,182.,38.,s.settings.launch==Launch::Classic) {
     s.settings.launch=Launch::Classic;if !s.smoke{s.settings.save()}
 }
 u.text("Applies to practice and games you host. Online, the host decides.",360.,310.,16.,0xbcae98,false);
 u.rect(360.,327.,560.,1.,0x6b5946);
 let rows=[("Move and aim","WASD and mouse"),("Auto-run toggle","N / pause menu"),("Mouse sensitivity","- / +"),("Sprint / sneak",if s.settings.view().sprint_j{"J, Ctrl or double W / Shift"}else{"Ctrl or double W / Shift"}),("Jump","Space"),("Strike","Left click"),("Block or draw bow","Hold right click"),("Cast / reel rod","Equip rod, right click"),("Trail / checkpoint","G / C in the lobby"),("Hotbar / inventory","1-9 or scroll / E"),("Drop equipment","Q"),("Change view","F5 or V"),("Chat / player list","T / Tab"),("Challenge / players / invite","F / P / I"),("Change mode / queue","M / R"),("Fullscreen / menu","F11 / Esc")];
 for (i,(a,b)) in rows.iter().enumerate(){let y=344.+i as f32*18.;u.text(a,366.,y,17.,CREAM,false);u.text(b,638.,y,17.,0xd2bd9b,false)}
 s.settings.sprint_button(u,360.,644.,268.,s.smoke);
 if u.button("Back",652.,644.,268.,40.,true){s.home()}
 }else if before==Panel::Wait{
     s.ui.label(if s.host.as_ref().is_some_and(net::Host::is_online){"Opening internet room…"}else{"Connecting…"},640.,340.,47.,GOLD);
     s.ui.label("Esc to cancel",640.,401.,25.,CREAM)
 }else if before==Panel::Connect{s.join_panel()}
 else if before==Panel::Lan{s.lan_panel()}
 else{
 s.text_entry(14);
 let u=&s.ui;u.frame(339.,219.,602.,288.,NIGHT,GOLD);
 u.label("Your name",640.,265.,41.,GOLD);
 u.label("Use up to 14 letters or numbers.",640.,308.,16.,CREAM);
 u.frame(367.,340.,546.,55.,BLUE,0x7196b9);
 let v=if s.buf.is_empty(){&s.name}else{&s.buf};
 u.label(&format!("{}_",v),640.,369.,25.,CREAM);
 if u.button("Back",368.,425.,224.,50.,false){s.home()}
 else if u.button("Save",612.,425.,300.,50.,true)||is_key_pressed(K::Enter){
 let n:String=s.buf.chars().filter(|c|c.is_alphanumeric()||*c=='_').collect();if !n.is_empty(){s.name=n}s.home()
 }
 }
 return
 }
 let Some(me)=s.visible.get(s.id).cloned()else{return};
 let lobby=me.enemy==0;
 let view=s.settings.view();
 let cam=s.gfx.render(&s.visible,&me,s.view,now as f32,view.fov+s.fov,view.bob,if s.in_build{Some(&s.sandbox)}else{None});
 s.horizon.draw(&cam,me.course.is_some(),now as f32);
 let u=&s.ui;
 if lobby{
 for p in &s.visible.p{
 if p.id==s.id||p.course.is_some()!=me.course.is_some()||p.enemy!=0{continue}
 let clip=cam.matrix()*(p.pos+vec3(0.,2.54,0.)).extend(1.);
 if clip.w<0.1{continue}
 let xy=clip.xy()/clip.w;
 let x=((xy.x+1.)*w*0.5-u.x)/u.s;let y=((1.-xy.y)*h*0.5-u.y)/u.s;
 if y<110.{continue}
 u.frame(x-74.,y-18.,148.,32.,NIGHT,0x5e7292);u.label(&p.name,x,y-2.,23.,GOLD);
 }
 if s.in_build {
     s.sandbox.hud(u,&me,s.autorun,s.settings.auto_sprint);
 }else if let Some(step)=me.course {
     u.trail_hud(&me,step,s.autorun,s.settings.auto_sprint);
 }else{
 u.frame(28.,28.,328.,86.,NIGHT,GOLD);
 u.text("Embervale Plaza",48.,55.,30.,GOLD,false);
 let line=if s.hosting_room(){format!("{} online    /    I   Invite friends",s.actual.p.len())}
 else if s.host.is_some(){format!("{}:39815    /    {} online",s.server_ip,s.actual.p.len())}
 else if let Some(link)=&s.net{format!("{} online    /    {}",s.actual.p.len(),link.route().label())}
 else{"Solo exploration".to_string()};
 u.text(&line,48.,90.,17.,CREAM,false);
 u.frame(866.,28.,385.,86.,NIGHT,0x687e9b);
 u.label(if me.queue{"Searching for a rival..."}else{MODES[s.mode]},1058.,55.,32.,GOLD);
 u.label(if s.net.is_none(){"M   Change mode      R   Practice"}else if me.queue{"R   Cancel matchmaking"}else{"M   Change mode      R   Queue"},1058.,88.,17.,CREAM);
 u.frame(274.,650.,732.,43.,NIGHT,0x536c8e);
 u.frame(469.,28.,342.,43.,NIGHT,GOLD);
 u.label("G   Sky Trail   /   120 jumps",640.,50.,22.,GOLD);
 u.label(if s.net.is_some(){if s.autorun{"N   Auto-run ON     F   Duel     P   Players     T   Chat     I   Invite     V   Camera"}else{"N   Auto-run OFF     F   Duel     P   Players     T   Chat     I   Invite     V   Camera"}}else{if s.autorun{"WASD   Move     N   Auto-run ON     Space   Jump     V   Camera     Esc   Menu"}else{"WASD   Move     N   Auto-run OFF     Space   Jump     V   Camera     Esc   Menu"}},640.,671.,23.,CREAM);
 }
 }else{
 let mut hud=me.clone();
 let key=s.settings.hotbars.display(&mut hud,s.controls.slot);
 u.duel_hud(&hud,s.visible.get(me.enemy),key);
 if s.autorun&&me.result==0{u.label("N   AUTO-RUN",640.,575.,17.,GOLD)}
 }
 if !s.in_build && (s.settings.auto_sprint || (lobby && me.course.is_none())) && me.result==0 && s.panel==Panel::None {
     let (x,y)=if lobby{(534.,81.)}else{(26.,26.)};
     u.shade(x,y,212.,30.,NIGHT,0.86,0.51,false);
     u.label(if !s.settings.auto_sprint{"Z    AUTO-SPRINT OFF"}else if me.running{"Z    AUTO-SPRINT   /   SPRINTING"}else{"Z    AUTO-SPRINT ON"},x+106.,y+15.,15.,GOLD);
 }
 if s.view!=2{u.reticle(&me,s.visible.get(me.enemy));}
 if s.panel==Panel::Share&&me.invite==0&&me.result==0{s.share_panel(now);return}
 if s.until>now{u.frame(462.,121.,356.,43.,NIGHT,BLUE);u.label(&s.toast,640.,143.,22.,GOLD)}
 if me.result!=0{
 let rival=s.actual.get(me.enemy).filter(|p|p.enemy==s.id && p.result!=0);
 u.results(&me,rival);
 let replay=match rival {
     None=>{u.label("Opponent left the match",640.,554.,22.,CREAM);false}
     Some(_) if me.rematch=>{u.label("Waiting for opponent...",640.,554.,22.,GOLD);false}
     Some(p)=>{
         let label=if p.bot{"Play again  [R]"}else if p.rematch{"Accept rematch  [R]"}else{"Rematch  [R]"};
         u.button(label,366.,531.,548.,46.,true)||is_key_pressed(K::R)
     }
 };
 if replay{s.cmd(Cmd::Rematch)}
 else if u.button("Return to lobby",366.,590.,268.,44.,rival.is_none())||is_key_pressed(K::Enter){s.cmd(Cmd::Leave)}
 else if u.button("Main menu",646.,590.,268.,44.,false){s.home()}
 return
 }
 if me.invite!=0{
 let n=s.actual.get(me.invite).map(|p|p.name.as_str()).unwrap_or("A player");
 u.fade();u.frame(389.,230.,502.,240.,NIGHT,GOLD);u.label("Duel challenge",640.,280.,42.,GOLD);u.label(&format!("{n} invites you to a {}",MODES[me.imode]),640.,334.,18.,CREAM);
 if u.button("Accept",425.,384.,203.,51.,true)||is_key_pressed(K::Y){s.cmd(Cmd::Accept)}
 else if u.button("Decline",650.,384.,203.,51.,false)||is_key_pressed(K::N){s.cmd(Cmd::Decline)}
 return
 }
 if s.panel!=Panel::Chat{
 for (j,line) in s.actual.chat.iter().rev().take(3).enumerate(){
 let y=593.-j as f32*26.;u.rect(23.,y-13.,344.,26.,NIGHT);
 u.text(&line.chars().take(36).collect::<String>(),32.,y,15.,CREAM,false)}
 }
 if s.panel==Panel::Chat{
 s.text_entry(100);let u=&s.ui;u.frame(28.,270.,860.,357.,NIGHT,GOLD);u.text("Server chat",47.,300.,31.,GOLD,false);
 for (j,line) in s.actual.chat.iter().rev().take(8).enumerate(){u.text(&line.chars().take(100).collect::<String>(),48.,535.-j as f32*27.,15.,CREAM,false)}
 u.frame(45.,566.,822.,42.,BLUE,0x7588a1);u.text(&format!("{}_",s.buf),56.,586.,15.,GOLD,false);
 if !s.just_chat&&is_key_pressed(K::Enter){if !s.buf.trim().is_empty(){s.cmd(Cmd::Talk(s.buf.clone()))}s.panel=Panel::None}
 }else if s.panel==Panel::Pause{
 u.fade();u.frame(315.,55.,650.,610.,NIGHT,GOLD);u.label(if me.enemy!=0&&s.net.is_some(){"Online duel in progress"}else{"Game menu"},640.,103.,40.,GOLD);
 s.settings.camera(u,360.,145.,&mut s.dragging,s.smoke);
 u.rect(360.,322.,560.,1.,0x6b5946);
 if let Some(level)=s.actual.get(me.enemy).filter(|q|q.bot&&s.net.is_none()).map(|q|q.level) {
     u.text("Difficulty",360.,349.,18.,CREAM,false);
     for (i,diff) in Difficulty::ALL.into_iter().enumerate(){
         if u.button(diff.label(),475.+112.*i as f32,330.,107.,38.,level==diff)
           &&s.actual.set_practice_level(me.id,diff) {
             s.settings.difficulty=diff;
             if !s.smoke{s.settings.save()}
         }
     }
 }else{
     u.label(if s.in_build{s.sandbox.save_status()}else if s.actual.launch==Launch::Low{"Knockback   /   Low lift"}else{"Knockback   /   Classic 1.8"},640.,348.,18.,CREAM);
 }
 s.settings.sprint_button(u,360.,382.,268.,s.smoke);
 if u.button(if s.autorun{"Auto-run ON   [N]"}else{"Auto-run OFF   [N]"},652.,382.,268.,40.,s.autorun){s.autorun=!s.autorun}
 else if lobby&&s.hosting_room()&&u.button("Invite friends",446.,432.,388.,48.,true){s.panel=Panel::Share;s.until=0.}
 else if !(lobby&&s.hosting_room())&&u.button("Resume",446.,432.,388.,48.,true){s.panel=Panel::None}
 else if s.in_build {
     if s.sandbox.confirm_clear {
         u.label("Clear all placed blocks and return to the island?",640.,511.,20.,CREAM);
         u.label("You can undo this until you close the game.",640.,547.,16.,GOLD);
         if u.button("Cancel",360.,588.,268.,46.,true){s.sandbox.confirm_clear=false}
         else if u.button("Clear all blocks",652.,588.,268.,46.,false){
             if let Some(i)=s.actual.at(s.id){s.sandbox.clear(&mut s.actual.p[i]);}
             s.return_to_island();
         }
     }else{
         let undo=u.button("Undo   [U]",360.,484.,174.,46.,false)||is_key_pressed(K::U);
         let redo=u.button("Redo   [Y]",553.,484.,174.,46.,false)||is_key_pressed(K::Y);
         let clear=u.button("Clear build...",746.,484.,174.,46.,false);
         let reset=u.button("Return to island   [C]",360.,536.,268.,46.,false)||is_key_pressed(K::C);
         let full=u.button("Fullscreen   [F11]",652.,536.,268.,46.,false);
         let home=u.button("Main menu",446.,588.,388.,46.,false);
         if undo||redo{
             if let Some(i)=s.actual.at(s.id){s.sandbox.edit_history(&mut s.actual.p[i],redo)}
             s.panel=Panel::None;
         }else if clear{s.sandbox.confirm_clear=true}
         else if reset{s.return_to_island()}
         else if full{s.fullscreen()}
         else if home{s.home()}
     }
 }
 else if u.button("Toggle fullscreen",446.,484.,388.,46.,false){s.fullscreen()}
 else if u.button(if lobby{"Players"}else{"Forfeit duel"},446.,536.,388.,46.,false){if lobby{s.panel=Panel::Players}else{s.cmd(Cmd::Leave)}}
 else if u.button(if s.hosting_room(){"Close room and leave"}else if s.host.is_some(){"Close server and leave"}else{"Main menu"},446.,588.,388.,46.,false){s.home()}
 }else if s.panel==Panel::Inventory{
 if s.in_build{s.sandbox.inventory(u)}else{s.equipment_panel(&me)}
 return
 }else if s.panel==Panel::Players||(!s.in_build&&is_key_down(K::Tab)){
 u.fade();u.frame(342.,42.,596.,636.,NIGHT,GOLD);u.label("Players",640.,90.,43.,GOLD);
 u.label(&format!("{}    /    {} connected",MODES[s.mode],s.actual.p.len()),640.,134.,17.,CREAM);
 let mut target=None;
 for (j,p) in s.actual.p.iter().filter(|p|!p.bot).enumerate(){
 let x=372.+(j/8)as f32*283.;let y=190.+(j%8)as f32*50.;
 u.text(&p.name,x,y,22.,CREAM,false);
 if p.id==s.id{u.label("You",x+193.,y,20.,GOLD)}
 else if p.enemy!=0{u.label("In duel",x+193.,y,20.,CREAM)}
 else if lobby&&s.panel==Panel::Players&&u.button("Duel",x+142.,y-16.,96.,34.,false){target=Some(p.id)}
 }
 if s.net.is_none(){u.label("Host or join a server to meet other players.",640.,357.,18.,CREAM)}
 if let Some(id)=target{s.challenge(id)}
 else if s.panel==Panel::Players&&u.button("Close",535.,593.,210.,46.,true){s.panel=Panel::None}
 }
}
struct Embervale;
impl Plugin for Embervale{
 fn build(&self,app:&mut App){app.add_systems(Update,(input,simulation,sync,motion,render).chain());}
}
fn main(){
 let args:Vec<_>=std::env::args().collect();
 if args.iter().any(|v|v=="--audio-test"){if !audio::probe(){std::process::exit(2)}return}
 if args.iter().any(|v|v=="--match-1.8"){
     let mut settings=settings::Settings::load();
     if !settings.import(){std::process::exit(2)}
     settings.save();
     if settings::Settings::load()!=settings{std::process::exit(3)}
     return
 }
 if args.iter().any(|v|v=="--network-test"){net::check();return}
 if args.iter().any(|v|v=="--internet-test"){net::check_internet(true);return}
 if args.iter().any(|v|v=="--online-test"){net::check_internet(false);return}
 if args.iter().any(|v|v=="--server"){let launch=if args.iter().any(|v|v=="--low-kb"){Launch::Low}else{Launch::Classic};let (_,keep)=net::host(net::PORT,launch).expect("Port unavailable");let _keep=keep;loop{std::thread::park()}}
 let motion_review=args.iter().any(|v|v=="--motion-review");
 let capture=motion_review||args.iter().any(|v|v=="--capture-demo");
 let playtest=capture||args.iter().any(|v|v=="--benchmark");
 let profile_test=args.iter().any(|v|v=="--test-profile");
 let smoke=playtest||profile_test||args.iter().any(|v|v=="--smoke");
 macroquad::Window::from_config(Conf{window_title:"Embervale".into(),icon:Some(brand::icon()),window_width:1280,window_height:720,sample_count:4,window_resizable:true,..Default::default()},async move{
 let _device=if smoke{None}else{audio::open()};
 let mut app=App::new();let mut client=Client::new();client.smoke=smoke;if !smoke||profile_test{client.settings=settings::Settings::load()}
 client.playtest=playtest;
 client.motion_review=motion_review;
 let mut exercise=playtest.then(||playtest::Run::new(capture));
 app.insert_non_send_resource(client).add_plugins(Embervale);
 let mut frame=0;
 loop{
 app.update();
 let mut s=app.world_mut().non_send_resource_mut::<Client>();
 if s.quit{break}
 if let Some(run)=&mut exercise {
     run.after_frame(&s);
     s.smoke_frame+=1;
     if s.smoke_frame>=if motion_review{playtest::REVIEW_FRAMES}else{playtest::FRAMES}{break}
 }else if smoke{
 if frame<3 {get_screen_data().export_png(&format!("test-hero{}.png",frame+1));s.skin=(s.skin+1)%3;}
 if frame==3{get_screen_data().export_png("test-menu.png");s.solo(true)}
 if frame==6{assert_eq!(s.view,0);get_screen_data().export_png("test-first.png");s.view=1;}
 if frame==9{s.panel=Panel::Inventory}
 if frame==10{get_screen_data().export_png("test-equipment.png");s.panel=Panel::None}
 if frame==20{
     let p=s.visible.get(s.id).unwrap();
     assert!(p.running && p.pos.z<5.7 && p.gait>1.);
     get_screen_data().export_png("test-third.png");
 }
 if frame==40{
     assert!(s.visible.get(s.id).unwrap().pos.y>1.);
     get_screen_data().export_png("test-jump.png");
     s.view=2
 }
 if frame==65{
     assert!(s.visible.get(s.id).unwrap().attack>0.);
     get_screen_data().export_png("test-crosscut.png");
     s.view=0
 }
 if frame==66{
     assert!(s.visible.get(s.id).unwrap().attack>0.);
     get_screen_data().export_png("test-swing.png");
 }
 if frame==79{
     assert!(s.visible.get(s.id).unwrap().blocking);
     get_screen_data().export_png("test-block.png");
     s.fullscreen()
 }
 if frame==98{get_screen_data().export_png("test-full.png");s.fullscreen()}
 if frame==108{get_screen_data().export_png("test-sky.png");s.solo(true)}
 if frame==121{
     assert!(s.visible.get(s.id).unwrap().float.is_some());
     get_screen_data().export_png("test-rod.png");
     s.solo(false)
 }
 if frame==127{get_screen_data().export_png("test-lobby.png");s.cmd(Cmd::Course)}
 if frame==132{
     let runner=s.visible.get(s.id).unwrap();
     assert_eq!(runner.course,Some(0));
     assert!((runner.yaw-course::facing(0).0).abs()<0.01);
     get_screen_data().export_png("test-course.png");s.view=1;
 }
 if frame==137{get_screen_data().export_png("test-trail.png");s.cmd(Cmd::Course)}
 if frame==141{
     assert!(s.visible.get(s.id).unwrap().course.is_none());
     s.solo(false);s.cmd(Cmd::Course);
 }
 if frame==145{
     assert_eq!(s.visible.get(s.id).unwrap().course,Some(0));
     s.view=0;s.solo(true);
     // Stationary sparring partner. Walk into range after the first knockback.
     s.actual.p[1].pos.z=4.2;
     s.actual.p[1].bot=false;
     s.actual.p[1].waiting=false;
 }
 if frame==153{
     assert!(s.visible.p.iter().any(|p|p.flash>0.3));
     get_screen_data().export_png("test-recoil.png");
 }
 if frame==158{get_screen_data().export_png("test-catch.png");}
 if frame==165{get_screen_data().export_png("test-recover.png");}
 if frame==185{
     assert_eq!(s.actual.p[1].hp,88);
     assert_eq!(s.actual.p[0].combo,2);
     get_screen_data().export_png("test-combo.png");s.panel=Panel::Pause;
 }
 if frame==188{
     get_screen_data().export_png("test-pause.png");
     s.panel=Panel::None;
     // Finish a real simulated round against the stationary practice target.
     for tick in 0..4800{
         let p=&s.actual.p[0];
         if p.result!=0{break}
         let d=s.actual.p[1].pos-p.pos;
         let c=Input{yaw:d.x.atan2(-d.z),pitch:((d.y-0.48)/d.xz().length().max(0.5)).atan(),
             z:if d.xz().length()>2.3{1.}else{0.},attack:tick%10==0,..Default::default()};
         s.cmd(Cmd::Controls(c));
         s.actual.update(STEP);
     }
     assert_eq!(s.actual.p[0].result,1);
     assert!(s.actual.p[0].score.dealt>=100);
 }
 if frame==191{
     get_screen_data().export_png("test-results.png");s.home();s.panel=Panel::Help;if !profile_test{s.settings.set_percent(65.)}
 }
 if frame==194{
     get_screen_data().export_png("test-controls.png");
     s.mode=2;s.settings.difficulty=Difficulty::Duelist;s.view=0;s.solo(true);
     s.actual.p[1].waiting=false;s.actual.p[1].pos.z=4.14;
 }
 if frame==214{get_screen_data().export_png("test-windup.png");}
 if frame==235{
     assert!(s.actual.p[0].score.received.is_some());
     get_screen_data().export_png("test-distance.png");
     s.panel=Panel::Pause;
 }
 if frame==237{
     get_screen_data().export_png("test-training.png");s.home();s.panel=Panel::Connect
 }
 if frame==239{get_screen_data().export_png("test-join.png");s.solo(false);}
 if frame==241{s.panel=Panel::Share}
 if frame==242{get_screen_data().export_png("test-invite.png");s.home();s.enter_build();}
 if frame==245{
     get_screen_data().export_png("test-build.png");
     if !s.settings.auto_sprint {s.settings.toggle_sprint(true)}
     let mut h=s.actual.p[0].clone();
     s.sandbox.bridge_preview(&mut h);
     s.controls=h.input;s.actual.p[0]=h;s.view=1;
 }
 if frame==252{get_screen_data().export_png("test-bridge.png");s.panel=Panel::Pause;}
 if frame==254{get_screen_data().export_png("test-build-menu.png");break
 }
 s.smoke_frame=frame+1;
 frame+=1
 }
 drop(s);next_frame().await;
 }
 });
}
