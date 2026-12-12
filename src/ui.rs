use macroquad::prelude::*;
use crate::graphics::color as c;
use crate::game::MODES;
pub const CREAM:u32=0xfff5d8;
pub const GOLD:u32=0xffd372;
pub const NIGHT:u32=0x0b1428;
pub const BLUE:u32=0x1a304b;
pub struct Ui{font:Font,small:Font,pub s:f32,pub x:f32,pub y:f32,pub sky:Texture2D,pub pics:[Texture2D;4]}
pub fn image(bytes:&[u8])->Texture2D{Texture2D::from_file_with_format(bytes,None)}
impl Ui{
 pub fn new()->Self{
 Self{font:load_ttf_font_from_bytes(include_bytes!("../assets/jersey.ttf")).unwrap(),small:load_ttf_font_from_bytes(include_bytes!("../assets/nunito.ttf")).unwrap(),s:1.,x:0.,y:0.,sky:image(include_bytes!("../assets/vale.png")),pics:[image(include_bytes!("../assets/hero.png")),image(include_bytes!("../assets/ranger.png")),image(include_bytes!("../assets/mage.png")),image(include_bytes!("../assets/fox.png"))]}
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
 pub fn fade(&self){draw_rectangle(0.,0.,screen_width(),screen_height(),Color::new(0.008,0.023,0.084,0.64))}
 pub fn frame(&self,x:f32,y:f32,w:f32,h:f32,base:u32,rim:u32){
 self.rect(x-3.,y+1.,w+6.,h+5.,0x070b15);self.rect(x-2.,y-2.,w+4.,h+4.,0x090d1a);
 self.rect(x,y,w,h,rim);self.rect(x+2.,y+2.,w-4.,h-4.,base);
 self.rect(x+3.,y+2.,w-6.,2.,if base==GOLD{0xfff4b3}else{0x425575})
 }
 pub fn text(&self,msg:&str,x:f32,y:f32,sz:f32,col:u32,center:bool){
 let font=if sz<=19.{&self.small}else{&self.font};
 let size=(sz*self.s).round().max(9.) as u16;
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
 self.label(msg,x+w*0.5,a+h*0.5-1.,(h*0.64).min(36.),if primary{NIGHT}else{CREAM});
 hover&&is_mouse_button_pressed(MouseButton::Left)
 }
 pub fn icon(&self,kind:usize,x:f32,y:f32,z:f32){
 let pt=|a:f32,b:f32|vec2(self.x+(x+a*z)*self.s,self.y+(y+b*z)*self.s);
 let stroke=|a:Vec2,b:Vec2,w:f32,col:u32|draw_line(a.x,a.y,b.x,b.y,w*z*self.s,c(col));
 if kind==1{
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
 pub fn menu(&self,name:&str,skin:usize,mode:&mut usize,active:bool)->u8{
 draw_texture_ex(&self.sky,0.,0.,WHITE,DrawTextureParams{dest_size:Some(vec2(screen_width(),screen_height())),..Default::default()});
 draw_rectangle(0.,0.,screen_width(),screen_height(),Color::new(0.01,0.03,0.08,0.07));
 let x=screen_width()*0.55;let y=screen_height()*0.744;let h=self.s*(212.+(get_time() as f32*2.7).sin()*2.5);
 draw_ellipse(x,y,82.*self.s,14.*self.s,0.,Color::new(0.12,0.061,0.07,0.42));
 let pic=&self.pics[skin];let w=h*pic.width()/pic.height();
 draw_texture_ex(pic,x-w*0.5,y-h,WHITE,DrawTextureParams{dest_size:Some(vec2(w,h)),..Default::default()});
 self.frame(42.,38.,66.,63.,0x174480,GOLD);self.icon(0,75.,70.,61.);
 for a in -4..=4{for b in [-4,4]{self.text("Embervale",122.+a as f32,68.+b as f32,80.,NIGHT,false)}}
 self.text("Embervale",122.,68.,80.,GOLD,false);
 self.frame(42.,137.,320.,459.,0x112039,0xe7ad48);
 self.label("Game Modes",202.,170.,34.,GOLD);
 for x in [69.,292.]{self.rect(x,169.,43.,2.,0xcb9344)}
 for x in [50.,350.]{for y in [145.,584.]{self.rect(x,y,5.,5.,GOLD)}}
 let mut event=0;
 for k in 0..3{
 let y=201.+k as f32*79.;let on=*mode==k;let hot=self.over(59.,y,286.,67.);
 self.frame(59.,y,286.,67.,if on{0x4c3728}else if hot{0x35557b}else{0x203550},if on{GOLD}else{0x506988});
 self.icon(k,101.,y+34.,55.);
 self.text(MODES[k],144.,y+23.,29.,if on{GOLD}else{CREAM},false);
 self.text(["Sword & bow","Bows only","Swords only"][k],144.,y+48.,15.,0xd7e0ef,false);
 if on{
 let x=self.x+317.*self.s;let dy=self.y+(y+34.)*self.s;
 draw_circle(x,dy,10.*self.s,c(GOLD));
 draw_line(x-5.*self.s,dy,x-1.*self.s,dy+4.*self.s,3.*self.s,c(NIGHT));
 draw_line(x-1.*self.s,dy+4.*self.s,x+6.*self.s,dy-4.*self.s,3.*self.s,c(NIGHT))
 }
 if active&&hot&&is_mouse_button_pressed(MouseButton::Left){*mode=k}
 }
 if self.button("Practice vs Bot",59.,445.,286.,60.,true){event=1}
 if self.button("Explore Lobby",59.,523.,286.,49.,false){event=2}
 if self.button("Host Server",849.,37.,154.,48.,false){event=3}
 if self.button("Join Server",1018.,37.,151.,48.,true){event=4}
 if self.button("F11",1183.,37.,65.,48.,false){event=5}
 let px=(x-self.x)/self.s;let py=((y-self.y)/self.s+47.).min(619.);
 if self.button("<",px-156.,py,46.,46.,false){event=6}
 if self.button(name,px-100.,py,200.,46.,false){event=7}
 if self.button(">",px+110.,py,46.,46.,false){event=8}
 self.label(["Sun Knight","Wildwood Ranger","Star Mage","Fox Scout"][skin],px,py+72.,25.,CREAM);
 if self.button("Controls",1094.,645.,145.,44.,false){event=9}
 if self.button("Quit",43.,645.,93.,44.,false){event=10}
 if active{event}else{0}
 }
}
