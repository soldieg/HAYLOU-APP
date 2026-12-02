//! Conservative historical contracts from PROT-001. No device I/O or runtime state.
#![forbid(unsafe_code)]
use ls16_protocol_core_v1::{parse_mode,parse_response,exact_tag,le_u32};
use std::fmt;
#[derive(Clone,Copy,PartialEq,Eq)]pub struct Goals{
 pub raw:[u16;5],pub residual:[u8;5],pub ot_distance:Option<u16>,pub ot_distance_mile:Option<u16>
}
impl fmt::Debug for Goals{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("Goals { private: redacted, fields: 5, residual: 5, later_fields: absent }")}}
pub fn goal_request(tx:&[u8])->bool{tx==[0x6f,0x50,0x70,1,0,0,0x8f]}
pub fn private_request(tx:&[u8])->bool{parse_mode(tx,0x70).is_ok_and(|f|matches!(f.opcode,0x50|0xbe))}
pub fn goals(body:&[u8])->Option<Goals>{
 if body.len()!=15{return None}
 let mut raw=[0;5];let mut residual=[0;5];
 for (i,c) in body.chunks_exact(3).enumerate(){raw[i]=u16::from_le_bytes([c[0],c[1]]);residual[i]=c[2]}
 Some(Goals{raw,residual,ot_distance:None,ot_distance_mile:None})
}
#[derive(Clone,Copy,PartialEq,Eq)]pub struct Window{start:u32,end:u32}
impl fmt::Debug for Window{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("Window { private: redacted }")}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum Error{Request,Response,Window,Count,Empty,Shape,Varint,Overflow,State}
fn window(tx:&[u8],selector:u8,tag:u8)->Result<Window,Error>{
 let f=parse_mode(tx,0x70).map_err(|_|Error::Request)?;
 if f.opcode!=0xbe||f.body.len()!=11||f.body[..3]!=[selector,tag,8]{return Err(Error::Request)}
 let start=u32::from_le_bytes(f.body[3..7].try_into().map_err(|_|Error::Request)?);
 let end=u32::from_le_bytes(f.body[7..11].try_into().map_err(|_|Error::Request)?);
 if start>end{return Err(Error::Window)}Ok(Window{start,end})
}
pub fn activity_window(tx:&[u8])->Result<Window,Error>{window(tx,2,1)}
pub fn count_window(tx:&[u8])->Result<Window,Error>{window(tx,0,2)}
pub fn same_window(activity:&[u8],count:&[u8])->bool{
 matches!((activity_window(activity),count_window(count)),(Ok(a),Ok(b)) if a==b)
}
pub fn is_activity(tx:&[u8])->bool{activity_window(tx).is_ok()}
#[derive(Clone,Copy,PartialEq,Eq)]pub struct Point{pub epoch_seconds:u32,pub state_code:u8}
impl fmt::Debug for Point{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("Point { private: redacted }")}}
#[derive(Clone,PartialEq,Eq)]pub struct Activity{points:Vec<Point>}
impl Activity{pub fn points(&self)->&[Point]{&self.points}pub const fn expected_frames(&self)->u32{1}}
impl fmt::Debug for Activity{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.debug_struct("Activity").field("points_count",&self.points.len()).field("expected_frames",&1).field("private",&"redacted").finish()}}
fn varint(b:&[u8],pos:&mut usize)->Result<u32,Error>{
 let mut v=0u64;
 for i in 0..5{
  let x=*b.get(*pos).ok_or(Error::Varint)?;*pos+=1;
  v|=u64::from(x&127)<<(7*i);
  if v>i32::MAX as u64{return Err(Error::Overflow)}
  if x&128==0{if i>0&&x==0{return Err(Error::Varint)}return Ok(v as u32)}
 }Err(Error::Varint)
}
fn points(body:&[u8],w:Window)->Result<Vec<Point>,Error>{
 if body.is_empty(){return Err(Error::Empty)}
 let mut pos=0;let mut anchor=None::<u32>;let mut out=Vec::new();
 while pos<body.len(){
  let tag=varint(body,&mut pos)?;let value=varint(body,&mut pos)?;
  let t=match tag{
   0=>{anchor=Some(value);value},
   1=>anchor.ok_or(Error::Shape)?.checked_add(value).ok_or(Error::Overflow)?,
   2=>anchor.ok_or(Error::Shape)?.checked_sub(value).ok_or(Error::Overflow)?,
   _=>return Err(Error::Shape)
  };
  let st=varint(body,&mut pos)?;let state=varint(body,&mut pos)?;
  if st!=12||state>2{return Err(Error::State)}
  if t<w.start||t>w.end{return Err(Error::Window)}
  out.push(Point{epoch_seconds:t,state_code:state as u8});
 }Ok(out)
}
/// Structural contract only: caller must independently establish same-capture provenance,
/// preceding unique count, exactly one response and validated digests. No complete-history claim.
pub fn counted_activity(tx:&[u8],rx:&[u8],count_tx:&[u8],count_rx:&[u8])->Result<Activity,Error>{
 let w=activity_window(tx)?;if count_window(count_tx)?!=w{return Err(Error::Window)}
 let b=parse_response(count_rx,0xbe,0x80).map_err(|_|Error::Response)?.body;
 if b.len()<3||b.len()>6{return Err(Error::Count)}
 let n=exact_tag(b,2,b.len()-2).map_err(|_|Error::Count)?;
 if le_u32(n).map_err(|_|Error::Count)?!=1{return Err(Error::Count)}
 let b=parse_response(rx,0xbe,0x80).map_err(|_|Error::Response)?.body;
 Ok(Activity{points:points(b,w)?})
}
#[cfg(test)]mod tests{
 use super::*;use ls16_protocol_core_v1::encode_frame;
 fn tx(sel:u8,tag:u8,a:u32,b:u32)->Vec<u8>{let mut v=vec![sel,tag,8];v.extend(a.to_le_bytes());v.extend(b.to_le_bytes());encode_frame(0xbe,0x70,&v).unwrap()}
 fn rx(b:&[u8])->Vec<u8>{encode_frame(0xbe,0x80,b).unwrap()}
 fn vi(v:&[u32])->Vec<u8>{let mut b=vec![];for &x in v{let mut x=x;while x>=128{b.push((x as u8&127)|128);x>>=7;}b.push(x as u8)}b}
 fn good(b:&[u8])->Result<Activity,Error>{counted_activity(&tx(2,1,900,1100),&rx(b),&tx(0,2,900,1100),&rx(&[2,1,1]))}
 #[test]fn goal_exact(){let g=goals(&[1,2,90,3,4,91,5,6,92,7,8,93,9,10,94]).unwrap();assert_eq!(g.raw,[513,1027,1541,2055,2569]);assert_eq!(g.residual,[90,91,92,93,94]);assert!(g.ot_distance.is_none()&&g.ot_distance_mile.is_none());for n in 0..=32{assert_eq!(goals(&vec![0;n]).is_some(),n==15)}assert!(!format!("{g:?}").contains("513"))}
 #[test]fn goals_request_exact(){let t=[0x6f,0x50,0x70,1,0,0,0x8f];assert!(goal_request(&t));for i in 0..7{let mut v=t;v[i]^=1;assert!(!goal_request(&v));}}
 #[test]fn absolute_delta(){let p=good(&vi(&[0,1000,12,0,1,10,12,1,2,10,12,2])).unwrap();assert_eq!(p.points().iter().map(|p|(p.epoch_seconds,p.state_code)).collect::<Vec<_>>(),vec![(1000,0),(1010,1),(990,2)]);assert!(!format!("{p:?}").contains("1000"));}
 #[test]fn canonical_varints(){for n in [0,1,127,128,16383,16384,i32::MAX as u32]{let b=vi(&[n]);let mut pos=0;assert_eq!(varint(&b,&mut pos),Ok(n));assert_eq!(pos,b.len())}for b in [&[0x80][..],&[0x80,0][..],&[0xff,0xff,0xff,0xff,8][..],&[0x80;6][..]]{assert!(varint(b,&mut 0).is_err())}}
 #[test]fn malformed_activity(){for v in [vec![],vi(&[0,1000]),vi(&[1,10,12,1]),vi(&[0,1000,12,3]),vi(&[0,1000,3,1]),vi(&[0,1200,12,1]),vi(&[0,1000,12,1,1,10]),[vi(&[0,1000,12,1]),vec![0x80]].concat()]{assert!(good(&v).is_err())}}
 #[test]fn count_exact(){let t=tx(2,1,900,1100);let c=tx(0,2,900,1100);let a=rx(&vi(&[0,1000,12,1]));for b in [&[][..],&[2,1,0],&[2,1,2],&[2,0],&[2,2,1],&[1,1,1],&[2,1,1,3,1,1]]{assert!(counted_activity(&t,&a,&c,&rx(b)).is_err())}for width in 1..=4{let mut b=vec![2,width,1];b.resize(2+width as usize,0);assert!(counted_activity(&t,&a,&c,&rx(&b)).is_ok())}}
 #[test]fn context_and_envelope(){let t=tx(2,1,900,1100);let a=rx(&vi(&[0,1000,12,1]));let c=rx(&[2,1,1]);for q in [tx(0,2,901,1100),tx(0,1,900,1100),tx(2,1,900,1100),tx(0,2,1100,900)]{assert!(counted_activity(&t,&a,&q,&c).is_err())}let mut broken=a.clone();broken.pop();assert!(counted_activity(&t,&broken,&tx(0,2,900,1100),&c).is_err());}
 #[test]fn overflow_underflow(){let t=tx(2,1,0,u32::MAX);let c=tx(0,2,0,u32::MAX);assert!(counted_activity(&t,&rx(&vi(&[0,1,12,0,2,2,12,1])),&c,&rx(&[2,1,1])).is_err());assert!(counted_activity(&t,&rx(&[0,0xff,0xff,0xff,0xff,8,12,1]),&c,&rx(&[2,1,1])).is_err());}
}
