use crate::game::*;
use std::{net::{TcpListener,TcpStream,ToSocketAddrs},io::{Read,Write,BufReader,BufRead},thread,sync::mpsc::{self,Sender,Receiver},time::{Instant,Duration}};
pub const PORT:u16=39815;
pub struct Link{pub tx:Sender<Cmd>,pub rx:Receiver<Result<(u32,World),String>>}
pub fn connect(addr:String,name:String,skin:usize)->Link{
 let (tx,commands)=mpsc::channel::<Cmd>();let (frames,rx)=mpsc::channel();
 thread::spawn(move||{
 let open=||->std::io::Result<TcpStream>{
 let host=if addr.contains(':'){addr}else{format!("{addr}:{PORT}")};
 let peer=host.to_socket_addrs()?.next().ok_or(std::io::ErrorKind::InvalidInput)?;
 let mut sock=TcpStream::connect_timeout(&peer,Duration::from_secs(4))?;
 sock.set_nodelay(true)?;sock.set_read_timeout(Some(Duration::from_secs(8)))?;
 writeln!(sock,"{}",serde_json::to_string(&Cmd::Join(name,skin))?)?;Ok(sock)};
 let Ok(sock)=open() else{let _=frames.send(Err("Could not reach that server".into()));return};
 let Ok(mut out)=sock.try_clone() else{return};
 thread::spawn(move||{for cmd in commands{if writeln!(out,"{}",serde_json::to_string(&cmd).unwrap()).is_err(){break}}let _=out.shutdown(std::net::Shutdown::Both);});
 let mut reader=BufReader::new(sock);
 loop{
 let mut line=String::new();
 if reader.by_ref().take(200000).read_line(&mut line).unwrap_or(0)==0{break}
 let Ok(state)=serde_json::from_str::<(u32,World)>(&line)else{break};
 if frames.send(Ok(state)).is_err(){return}
 }
 let _=frames.send(Err("Disconnected from the server".into()));
 });
 Link{tx,rx}
}
struct Client{id:u32,s:TcpStream,buf:Vec<u8>,out:Vec<u8>,seen:Instant,msg:Instant,bad:bool}
pub fn host(port:u16,launch:Launch)->std::io::Result<(u16,Sender<()>)>{
 let l=TcpListener::bind(("0.0.0.0",port))?;l.set_nonblocking(true)?;let addr=l.local_addr()?.port();
 let (stop,rx)=mpsc::channel();
 thread::spawn(move||{
 let mut w=World{launch,..Default::default()};let mut clients:Vec<Client>=Vec::new();let mut id=0;
 let mut frame=Instant::now();let mut prev=frame;let mut acc=0.;
 while rx.try_recv().is_err(){
 let now=Instant::now();
 if let Ok((s,_))=l.accept(){if clients.len()<16{
 id+=1;let _=s.set_nodelay(true);let _=s.set_nonblocking(true);
 clients.push(Client{id,s,buf:vec![],out:vec![],seen:now,msg:now-Duration::from_secs(1),bad:false});
 }}
 for peer in &mut clients{
 let mut data=[0u8;4096];
 match peer.s.read(&mut data){
 Ok(0)=>peer.bad=true,
 Ok(n)=>{peer.buf.extend_from_slice(&data[..n]);
 while let Some(end)=peer.buf.iter().position(|v|*v==10){
 let raw:Vec<_>=peer.buf.drain(..=end).collect();
 if let Ok(cmd)=serde_json::from_slice::<Cmd>(&raw){
 if matches!(cmd,Cmd::Talk(_)){if peer.msg.elapsed().as_millis()<450{continue}peer.msg=now}
 peer.seen=now;w.act(peer.id,cmd)
 }}
 if peer.buf.len()>8192{peer.bad=true}
 }
 Err(e)=>if e.kind()!=std::io::ErrorKind::WouldBlock{peer.bad=true}
 }
 if peer.seen.elapsed().as_secs()>9{peer.bad=true}
 }
 clients.retain(|c|{if c.bad{w.remove(c.id)}!c.bad});
 acc+=(now-prev).as_secs_f32().min(0.1);prev=now;
 while acc>=STEP{w.update(STEP);acc-=STEP}
 if frame.elapsed()>=Duration::from_millis(24){
 frame=now;
 for c in &mut clients{
 if c.out.is_empty()&&w.get(c.id).is_some(){
 c.out=serde_json::to_vec(&(c.id,&w)).unwrap();c.out.push(10)}
 if !c.out.is_empty(){match c.s.write(&c.out){
 Ok(n)=>{c.out.drain(..n);}
 Err(e)=>if e.kind()!=std::io::ErrorKind::WouldBlock{c.bad=true}
 }}
 }
 }
 thread::sleep(Duration::from_millis(2));
 }
 });
 Ok((addr,stop))
}
pub fn check(){
 let low=thread::spawn(||check_profile(Launch::Low));
 let classic=check_profile(Launch::Classic);
 let low=low.join().unwrap();
 std::fs::write("network-test.txt",format!("Two-client tests passed for both hosts. Peak heights: Low {low:.3}, Classic {classic:.3}. Queued parkour, chat, challenge, accept, movement, hits, matching contact points, scores and rematch passed.")).unwrap();
}
fn check_profile(launch:Launch)->f32{
 let (port,stop)=host(0,launch).unwrap();let a=connect(format!("127.0.0.1:{port}"),"Rowan".into(),0);let b=connect(format!("127.0.0.1:{port}"),"Fox".into(),3);
 let recv=|l:&Link|l.rx.recv_timeout(Duration::from_secs(2)).unwrap().unwrap();
 let (x,wa)=recv(&a);let (y,wb)=recv(&b);
 assert_eq!((wa.launch,wb.launch),(launch,launch));
 a.tx.send(Cmd::Queue(0)).unwrap();
 a.tx.send(Cmd::Course).unwrap();
 let mut on_trail=false;
 for _ in 0..40 {
     let (_,w)=recv(&b);
     if w.get(x).is_some_and(|p|p.course==Some(0)&&p.queue){on_trail=true;break}
 }
 assert!(on_trail,"second player should see queued runner");
 a.tx.send(Cmd::Talk("Hello".into())).unwrap();a.tx.send(Cmd::Duel(y,2)).unwrap();
 let mut ok=false;
 for _ in 0..20{let (_,w)=recv(&b);if w.get(y).unwrap().invite==x&&!w.chat.is_empty(){ok=true;break}}
 assert!(ok);b.tx.send(Cmd::Accept).unwrap();
 let mut won=false;let mut peak=0.0_f32;
 let mut final_score=Score::default();
 let mut contact_a=None;let mut contact_b=None;
 for n in 0..1200{
 let (_,w)=recv(&a);let me=w.get(x).unwrap();
 if me.enemy!=0{assert!(me.course.is_none());let q=w.get(y).unwrap();peak=peak.max(q.pos.y);
 if contact_a.is_none(){contact_a=q.contact.map(|v|v.point)}
 let d=q.pos-me.pos;if n%30==0{println!("{n} {} {:?} {:?} {}", me.elapsed,me.pos,q.pos,q.hp)} a.tx.send(Cmd::Controls(Input{z:if d.length()>2.4{1.}else{0.},yaw:d.x.atan2(-d.z),attack:true,sprint:true,..Default::default()})).unwrap()}
 b.tx.send(Cmd::Controls(Input::default())).unwrap();
 if me.result==1{won=true;final_score=me.score;break}
 }
 assert!(won);
 let mut lost=false;
 for _ in 0..1250 {
    let (_,w)=recv(&b);
    if contact_b.is_none(){contact_b=w.get(y).unwrap().contact.map(|v|v.point)}
    if w.get(y).unwrap().result == -1 {
        assert_eq!(w.get(x).unwrap().score,final_score);
        assert!(final_score.dealt>=100&&final_score.landed>=12);
        lost=true;break;
    }
 }
 assert!(lost,"Both clients must agree on the winner");
 assert!(contact_a.is_some());
 assert_eq!(contact_a,contact_b,"Both clients must agree on the contact point");
 a.tx.send(Cmd::Rematch).unwrap();
 let wait_for=|link:&Link,ready:fn(&Hero,&Hero)->bool|{
     for _ in 0..80 {
         let (_,w)=recv(link);
         if ready(w.get(x).unwrap(),w.get(y).unwrap()){return}
     }
     panic!("rematch state did not arrive");
 };
 wait_for(&b,|a,b|a.rematch && b.result == -1);
 b.tx.send(Cmd::Rematch).unwrap();
 for link in [&a,&b] {
     wait_for(link,|a,b|a.elapsed<2. && b.elapsed<2. && a.hp==100 && b.hp==100
         && a.result==0 && b.result==0 && a.mode==2 && b.mode==2
         && a.score==Score::default() && b.score==Score::default());
 }
 let _=stop.send(());
 assert!(if launch==Launch::Low{peak>0.23 && peak<0.29}else{peak>1.0});
 peak
}
