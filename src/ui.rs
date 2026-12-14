use macroquad::prelude::*;
use crate::graphics::color as c;
use crate::game::{Difficulty,Hero,MODES};
pub const CREAM:u32=0xfff5d8;
pub const GOLD:u32=0xffd372;
pub const NIGHT:u32=0x0b1428;
pub const BLUE:u32=0x1a304b;
pub struct Ui{font:Font,small:Font,pub s:f32,pub x:f32,pub y:f32}
pub fn image(bytes:&[u8])->Texture2D{Texture2D::from_file_with_format(bytes,None)}
impl Ui{
 pub fn new()->Self{
 let small=load_ttf_font_from_bytes(include_bytes!("../assets/nunito.ttf")).unwrap();
 let font=std::env::var_os("WINDIR")
    .and_then(|root|std::fs::read(std::path::PathBuf::from(root).join("Fonts/georgia.ttf")).ok())
    .and_then(|data|load_ttf_font_from_bytes(&data).ok()).unwrap_or_else(||small.clone());
 Self{font,small,s:1.,x:0.,y:0.}
 }
 pub fn resize(&mut self){self.s=(screen_width()/1280.).min(screen_height()/720.);self.x=(screen_width()-self.s*1280.)*0.5;self.y=(screen_height()-self.s*720.)*0.5}
 pub fn rect(&self,x:f32,y:f32,w:f32,h:f32,tone:u32){draw_rectangle(self.x+x*self.s,self.y+y*self.s,w*self.s,h*self.s,c(tone))}
 // Ten hand-drawn hearts. Fill each from the left in one-HP increments.
 pub fn hearts(&self,x:f32,y:f32,hp:i32,flash:f32){
     let rows=[(2,5),(1,6),(0,7),(0,7),(0,7),(1,7),(2,7),(3,7),(4,7),(5,7),(6,7)];
     for index in 0..10 {
         let left=x+index as f32*30.;
         let filled=((hp-index*10).clamp(0,10) as f32*2.8).round();
         for (row,(a,b)) in rows.iter().enumerate(){
             let top=y+row as f32*2.;
             for (lo,hi) in [(*a,*b),(14-b,14-a)] {
                 let offset=lo as f32*2.;
                 let width=(hi-lo) as f32*2.;
                 self.rect(left+offset,top,width,2.,0x492438);
                 let active=(filled-offset).clamp(0.,width);
                 if active>0. {
                     let tone=if flash>0.36{0xffb3ad}else if row<5{0xff5265}else{0xe72e51};
                     self.rect(left+offset,top,active,2.,tone);
                 }
             }
         }
         if filled>=8. {self.rect(left+4.,y+4.,4.,4.,0xffc5ab)}
     }
 }
 pub fn duel_hud(&self,me:&Hero,rival:Option<&Hero>,slot:usize){
     let panel=|x:f32,y:f32,w:f32,h:f32|{
         draw_rectangle(self.x+x*self.s,self.y+y*self.s,w*self.s,h*self.s,Color::new(0.023,0.069,0.11,0.88));
         self.rect(x,y,w,1.5,0xd2b079);
     };
     if let Some(enemy)=rival {
         panel(470.,18.,340.,70.);
         let enemy_label=if enemy.bot {format!("{}   /   {}",enemy.name,enemy.level.label())}else{enemy.name.clone()};
         self.text(&enemy_label,488.,39.,21.,CREAM,false);
         self.label(&format!("{} HP",enemy.hp),757.,39.,17.,GOLD);
         self.hearts(491.,55.,enemy.hp,enemy.flash);
         if enemy.waiting {
             panel(468.,110.,344.,38.);
             self.label("Move or attack to begin",640.,129.,21.,CREAM);
         }
     }
     if me.combo>=2 && me.combo_time>0. {
         panel(843.,32.,150.,42.);
         self.label(&format!("{} HIT COMBO",me.combo),918.,52.,18.,GOLD);
         self.rect(843.,72.,150.*me.combo_time/2.,2.,0x72efdf);
     }
     let status=if me.blocking{"Blocking"}else if me.running{"Sprinting"}else if me.low>0.12{"Sneaking"}else if me.charge>0.{"Drawing"}else{MODES[me.mode]};
     panel(383.,585.,514.,103.);
     self.hearts(395.,596.,me.hp,me.flash);
     self.label(status,793.,607.,19.,CREAM);
     for i in 0..9{
         let x=391.+i as f32*55.6;
         if i==slot{
             self.rect(x,626.,52.,54.,GOLD);
             self.rect(x+2.,628.,48.,50.,0x1d4951);
         }else{self.rect(x,626.,52.,54.,0x18303e)}
         self.text(&(i+1).to_string(),x+4.,635.,12.,if i==slot{GOLD}else{CREAM},false);
         if me.gear[i]!=0{self.icon(match me.gear[i]{1=>2,3=>3,_=>1},x+28.,654.,42.)}
     }
     if me.charge>0.{
         self.rect(589.,392.,102.,6.,NIGHT);
         self.rect(590.,393.,100.*me.charge,4.,if me.charge>=0.999{0x7afcdb}else{GOLD});
     }
     if me.flash>0.23 {
         let amount=(me.flash-0.23)/0.27;
         for i in 0..18{
             let t=i as f32/18.;
             let width=3.*self.s;
             let x=t*54.*self.s;
             draw_rectangle_lines(x,x,screen_width()-2.*x,screen_height()-2.*x,width*2.,
                 Color::new(0.94,0.12,0.11,0.48*amount*(1.-t).powi(2)));
         }
     }
 }
 pub fn reticle(&self,rival:Option<&Hero>){
     let center=vec2(screen_width(),screen_height())*0.5;
     let scale=self.s.clamp(0.8,2.);
     let stroke=|v:Vec2,a:f32,b:f32,width:f32,tone:Color|{
         let p=center+v*a*scale;
         let q=center+v*b*scale;
         draw_line(p.x,p.y,q.x,q.y,width*scale,tone);
     };
     for v in [Vec2::X,Vec2::Y,-Vec2::X,-Vec2::Y] {
         stroke(v,2.,10.,3.4,c(NIGHT));
         stroke(v,3.,9.,1.6,WHITE);
     }
     if let Some(target)=rival.filter(|p|p.flash>0.30) {
         let t=(0.5-target.flash)*5.;
         for v in [vec2(1.,1.),vec2(-1.,1.),vec2(1.,-1.),vec2(-1.,-1.)] {
             let mut tone=if target.crit{c(GOLD)}else{c(0x95ffed)};
             tone.a=1.-t*t;
             stroke(v,6.+5.*t,13.+4.*t,4.,Color::new(0.04,0.09,0.12,tone.a*0.76));
             stroke(v,6.+5.*t,13.+4.*t,2.,tone);
         }
         if target.crit {self.label("Critical",640.,411.,23.,GOLD)}
     }
 }
 pub fn fade(&self){draw_rectangle(0.,0.,screen_width(),screen_height(),Color::new(0.008,0.023,0.084,0.64))}
 pub fn frame(&self,x:f32,y:f32,w:f32,h:f32,base:u32,rim:u32){
 self.rect(x-3.,y+1.,w+6.,h+5.,0x070b15);self.rect(x-2.,y-2.,w+4.,h+4.,0x090d1a);
 self.rect(x,y,w,h,rim);self.rect(x+2.,y+2.,w-4.,h-4.,base);
 self.rect(x+3.,y+2.,w-6.,2.,if base==GOLD{0xfff4b3}else{0x425575})
 }
 pub fn text(&self,msg:&str,x:f32,y:f32,sz:f32,col:u32,center:bool){
 let font=if sz<32.{&self.small}else{&self.font};
 let size=(sz*0.89*self.s).round().max(9.) as u16;
 let dims=measure_text(msg,Some(font),size,1.);
 let x=self.x+self.s*x-if center{dims.width*0.5}else{0.};let y=self.y+y*self.s+dims.offset_y-dims.height*0.5;
 for (offset,color) in [(if sz>=24.{2.}else{1.},0x080f1f),(0.,col)]{
 if offset>0.&&col==NIGHT{continue}
 draw_text_ex(msg,x.round(),(y+offset*self.s).round(),TextParams{font:Some(font),font_size:size,color:c(color),..Default::default()});
 }
 }
 pub fn label(&self,msg:&str,x:f32,y:f32,sz:f32,col:u32){self.text(msg,x,y,sz,col,true)}
 pub fn over(&self,x:f32,y:f32,w:f32,h:f32)->bool{
 let (mx,my)=mouse_position();Rect::new(x,y,w,h).contains(vec2((mx-self.x)/self.s,(my-self.y)/self.s))
 }
 pub fn button(&self,msg:&str,x:f32,y:f32,w:f32,h:f32,primary:bool)->bool{
 let hover=self.over(x,y,w,h);let a=if hover{y-2.}else{y};
 self.frame(x,a,w,h,if primary{if hover{0xffe693}else{GOLD}}else if hover{0x324d6c}else{BLUE},if primary{0xffef9a}else if hover{GOLD}else{0x7891ae});
 if primary{self.rect(x+2.,a+h-6.,w-4.,4.,0xc7781c)}
 self.label(msg,x+w*0.5,a+h*0.5-1.,(h*0.54).min(28.),if primary{NIGHT}else{CREAM});
 hover&&is_mouse_button_pressed(MouseButton::Left)
 }
 pub fn icon(&self,kind:usize,x:f32,y:f32,z:f32){
 let pt=|a:f32,b:f32|vec2(self.x+(x+a*z)*self.s,self.y+(y+b*z)*self.s);
 let stroke=|a:Vec2,b:Vec2,w:f32,col:u32|draw_line(a.x,a.y,b.x,b.y,w*z*self.s,c(col));
 if kind==3{
     stroke(pt(-0.33,0.38),pt(0.13,-0.38),0.095,0x99623e);
     stroke(pt(0.13,-0.38),pt(0.29,0.16),0.022,CREAM);
     let dot=pt(0.29,0.16);draw_circle(dot.x,dot.y,0.09*z*self.s,c(0xf34736));
 }else if kind==1{
 for j in 0..18{let f=j as f32/18.;let g=f+1./18.;
 let loc=|a:f32|pt(-0.36+a*0.72+0.19*(a*3.14).sin(),-0.36+a*0.72-0.19*(a*3.14).sin());
 stroke(loc(f),loc(g),0.096,0x8b4e21);stroke(loc(f),loc(g),0.048,GOLD)}
 stroke(pt(-0.36,-0.36),pt(0.36,0.36),0.024,CREAM);stroke(pt(-0.36,0.35),pt(0.27,-0.27),0.052,0xe7ab61);stroke(pt(-0.33,0.32),pt(-0.16,0.15),0.105,0x62d78c);
 draw_triangle(pt(0.37,-0.37),pt(0.29,-0.13),pt(0.13,-0.29),c(0xc9ecff));
 }else{
 for k in if kind==2{vec![1.]}else{vec![1.,-1.]}{
 let grip=pt(-k*0.31,0.31);let tip=pt(k*0.345,-0.345);
 stroke(grip,tip,0.162,NIGHT);stroke(grip,tip,0.093,0xb06939);
 stroke(pt(-k*0.11,0.11),tip,0.108,0x8ac4ee);stroke(pt(-k*0.11,0.085),tip,0.052,0xf4ffff);
 stroke(pt(-k*0.27,0.01),pt(-k*0.01,0.27),0.085,GOLD);
 let gem=pt(-k*0.145,0.145);draw_circle(gem.x,gem.y,z*0.052*self.s,c(if kind==2{0xef3555}else{0x3d8bea}));
 }}
 }
 pub fn menu(&self,name:&str,skin:usize,mode:&mut usize,difficulty:Difficulty,active:bool)->u8{
 let (w,h)=(screen_width(),screen_height());
 // Soft edge gradients keep the live 3D preview visible behind the controls.
 let gradient=|a:Vec2,b:Vec2,delta:Vec2,alpha:f32| {
     let mut mesh=Mesh{vertices:Vec::new(),indices:Vec::new(),texture:None};
     for i in 0..=16u16 {
         let t=i as f32/16.;
         let tone=Color::new(0.02,0.075,0.11,alpha*(1.-t*t));
         for p in [a,b] {mesh.vertices.push(Vertex::new2((p+delta*t).extend(0.),Vec2::ZERO,tone))}
         let j=i*2;
         if i>0 {mesh.indices.extend_from_slice(&[j-2,j-1,j,j-1,j+1,j]);}
     }
     draw_mesh(&mesh);
 };
 gradient(Vec2::ZERO,vec2(0.,h),vec2(w*0.51,0.),0.965);
 gradient(vec2(0.,h),vec2(w,h),vec2(0.,-h*0.26),0.83);
 let diamond=|x:f32,y:f32,r:f32,col:u32|{
     let p=vec2(self.x+x*self.s,self.y+y*self.s);
     let a=Vec2::X*r*self.s;
     let b=Vec2::Y*r*self.s;
     draw_triangle(p-a,p-b,p+a,c(col));draw_triangle(p-a,p+b,p+a,c(col));
 };
 let action=|msg:&str,x:f32,y:f32,width:f32,height:f32,main:bool| {
     let hot=active&&self.over(x,y,width,height);
     let ink=if main{NIGHT}else{CREAM};
     self.rect(x,y,width,height,if main{if hot{0xffebac}else{0xf4cf84}}else if hot{0x306462}else{0x112e38});
     let line=if main{0xb68851}else if hot{GOLD}else{0x72908c};
     self.rect(x,y,width,1.5,line);self.rect(x,y+height-1.5,width,1.5,line);
     self.label(msg,x+width*0.5,y+height*0.5,if main{25.}else{21.},ink);
     hot&&is_mouse_button_pressed(MouseButton::Left)
 };
 self.text("Embervale",54.,79.,76.,CREAM,false);
 self.rect(57.,135.,131.,1.4,GOLD);diamond(202.,136.,6.,GOLD);self.rect(216.,135.,131.,1.4,GOLD);
 self.text("D U E L   M O D E",58.,179.,17.,GOLD,false);
 let mut event=0;
 for k in 0..3{
     let y=202.+k as f32*76.;
     let on=*mode==k;
     let hot=active&&self.over(56.,y,304.,68.);
     if on||hot {
         self.rect(56.,y,304.,68.,if on{0x1f514f}else{0x163944});
         self.rect(56.,y,3.,68.,GOLD);
         diamond(335.,y+34.,6.,GOLD);
     }
     self.icon(k,94.,y+34.,47.);
     self.text(MODES[k],133.,y+22.,25.,if on{GOLD}else{CREAM},false);
     self.text(["Sword, bow and rod","Bows only","Swords only"][k],134.,y+48.,16.,0xc6dfda,false);
     if hot&&is_mouse_button_pressed(MouseButton::Left){*mode=k}
 }
 self.text("P R A C T I C E    L E V E L",58.,441.,15.,GOLD,false);
 for (i,level) in Difficulty::ALL.into_iter().enumerate(){
     let x=56.+i as f32*77.;
     let hot=active&&self.over(x,457.,73.,36.);
     let on=level==difficulty;
     self.rect(x,457.,73.,36.,if on{0x694c33}else if hot{0x44504a}else{0x192325});
     self.label(level.label(),x+36.5,475.,16.,if on{GOLD}else{CREAM});
     if on {self.rect(x,491.,73.,2.,GOLD)}
     if hot&&is_mouse_button_pressed(MouseButton::Left){event=12+i as u8}
 }
 if action("Practice vs Bot",56.,504.,304.,49.,true){event=1}
 if action("Explore Lobby",56.,564.,158.,45.,false){event=2}
 if action("Sky Trail",224.,564.,136.,45.,false){event=11}
 if action("Host Server",841.,34.,156.,46.,false){event=3}
 if action("Join Server",1008.,34.,156.,46.,false){event=4}
 if action("F11",1175.,34.,62.,46.,false){event=5}
 let px=706.;
 if action("<",px-158.,588.,46.,46.,false){event=6}
 if action(name,px-102.,588.,204.,46.,false){event=7}
 if action(">",px+112.,588.,46.,46.,false){event=8}
 #[cfg(skinned)]
 let classes=["Paladin","Archer","Vanguard","Ninja"];
 #[cfg(not(skinned))]
 let classes=["Sun Knight","Wildwood Ranger","Star Mage","Fox Scout"];
 self.label(classes[skin],px,662.,23.,CREAM);
 if action("Controls",1092.,634.,145.,43.,false){event=9}
 if action("Quit",56.,634.,97.,43.,false){event=10}
 if active{event}else{0}
 }
}
