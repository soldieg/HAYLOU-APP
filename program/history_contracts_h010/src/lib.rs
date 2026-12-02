//! Offline history contracts. No transport, command generation or physical authorization.
//! Scope and observation IDs are supplied by a trusted offline fixture caller; not device authentication.
#![forbid(unsafe_code)]
use ls16_protocol_core_v1::{parse_response,tlvs,le_u32,TlvPolicy};
use std::collections::BTreeSet;
const MAX:u32=0x7fff_ffff;
const FRAME_LIMIT:usize=128;
const POINT_LIMIT:usize=4096;
const BODY_LIMIT:usize=16384;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Origin{Synthetic,Historical}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Kind{Sport=1,Activity=2,Sleep=3,Heart=4,Stress=5,Spo2=6}
impl Kind{
 fn fields(self)->&'static [u32]{match self{Self::Sport=>&[3,4,5,6],Self::Activity=>&[12],Self::Sleep=>&[13],Self::Heart=>&[7],Self::Stress=>&[10],Self::Spo2=>&[11]}}
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Window{pub start:u32,pub end:u32}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Scope{pub session:u64,pub generation:u64,pub task:u64,pub origin:Origin,pub kind:Kind,pub window:Window}
impl Scope{fn valid(self)->bool{self.session!=0&&self.generation!=0&&self.task!=0&&self.window.start<=self.window.end}}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Count{Absent,Empty,MissingTag,Explicit(u32),Opaque}
/// Body is the already scoped response to a count request. Missing tag is not zero.
pub fn count_body(body:Option<&[u8]>,kind:Kind)->Count{
 let Some(b)=body else{return Count::Absent};
 if b.is_empty(){return Count::Empty}
 if b.len()>BODY_LIMIT{return Count::Opaque}
 let Ok(fields)=tlvs(b,TlvPolicy::EXTENDED)else{return Count::Opaque};
 let mut target=None;
 for (tag,v) in fields{
  if !(1..=6).contains(&tag){return Count::Opaque}
  let Ok(n)=le_u32(v)else{return Count::Opaque};
  if n>MAX{return Count::Opaque}
  if tag==kind as u8{target=Some(n)}
 }
 target.map(Count::Explicit).unwrap_or(Count::MissingTag)
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum ShapeError{Empty,Limit,Truncated,Noncanonical,Overflow,MissingAnchor,OutsideWindow,UnknownField,DuplicateField,IncompletePoint,UnknownActivity}
fn varint(b:&[u8],i:&mut usize)->Result<u32,ShapeError>{
 let mut v=0u64;
 for k in 0..5{
  let x=*b.get(*i).ok_or(ShapeError::Truncated)?;*i+=1;v|=u64::from(x&127)<<(7*k);
  if v>u64::from(MAX){return Err(ShapeError::Overflow)}
  if x<128{if k!=0&&x==0{return Err(ShapeError::Noncanonical)}return Ok(v as u32)}
 }
 Err(ShapeError::Overflow)
}
/// Structural count only; values/timestamps are never returned or persisted.
/// The SDK-only categories are synthetic/reference tests, not confirmed B45 support.
pub fn point_count(b:&[u8],kind:Kind,w:Window)->Result<usize,ShapeError>{
 if b.is_empty(){return Err(ShapeError::Empty)}
 if b.len()>BODY_LIMIT{return Err(ShapeError::Limit)}
 if w.start>w.end{return Err(ShapeError::OutsideWindow)}
 let fields=kind.fields();let mut seen=BTreeSet::new();
 let mut anchor=None;let mut t=None;let mut points=0usize;let mut i=0;
 let finish=|t:Option<u32>,seen:&BTreeSet<u32>,points:&mut usize|{
  if t.is_some(){if seen.len()!=fields.len(){return Err(ShapeError::IncompletePoint)}
   *points+=1;if *points>POINT_LIMIT{return Err(ShapeError::Limit)}
  }Ok(())
 };
 while i<b.len(){
  let tag=varint(b,&mut i)?;let v=varint(b,&mut i)?;
  if tag<=2{
   finish(t,&seen,&mut points)?;seen.clear();
   let next=match tag{0=>{anchor=Some(v);v},1=>anchor.ok_or(ShapeError::MissingAnchor)?.checked_add(v).ok_or(ShapeError::Overflow)?,_=>anchor.ok_or(ShapeError::MissingAnchor)?.checked_sub(v).ok_or(ShapeError::Overflow)?};
   if next<w.start||next>w.end{return Err(ShapeError::OutsideWindow)}t=Some(next);
  }else{
   if t.is_none()||!fields.contains(&tag){return Err(ShapeError::UnknownField)}
   if !seen.insert(tag){return Err(ShapeError::DuplicateField)}
   if kind==Kind::Activity&&v>2{return Err(ShapeError::UnknownActivity)}
  }
 }
 finish(t,&seen,&mut points)?;
 if points==0{return Err(ShapeError::IncompletePoint)}Ok(points)
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Outcome{
 Pending,CountAbsent,CountEmpty,CountTagAbsent,CountOpaque,ExplicitZeroNoDetail,
 Limit,NoDetail,Incomplete,EmptyDetail,OpaqueDetail,ScopeMismatch,Sequence,
 DuplicateObservation,ExcessFrames,StructureMatched,Cancelled
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Report{
 pub outcome:Outcome,pub origin:Origin,pub count:Count,pub frames:usize,pub points:usize,
 pub task_count_satisfied:bool,pub full_semantics_proved:bool,pub current_device_state_proved:bool
}
pub struct SyncTask{
 scope:Scope,count:Count,count_observation_id:u64,count_order:u64,last_order:u64,seen:BTreeSet<u64>,frames:usize,points:usize,state:Outcome
}
impl SyncTask{
 pub fn new(scope:Scope,count_observation_id:u64,count_order:u64,count_response:Option<&[u8]>)->Self{
  let c=match count_response{
   None=>Count::Absent,
   Some(raw)=>parse_response(raw,0xbe,0x80).map(|f|count_body(Some(f.body),scope.kind)).unwrap_or(Count::Opaque)
  };
  let state=if !scope.valid()||count_observation_id==0||count_order==0{Outcome::ScopeMismatch}else{match c{
   Count::Absent=>Outcome::CountAbsent,Count::Empty=>Outcome::CountEmpty,Count::MissingTag=>Outcome::CountTagAbsent,Count::Opaque=>Outcome::CountOpaque,
   Count::Explicit(n) if n as usize>FRAME_LIMIT=>Outcome::Limit,Count::Explicit(_)=>Outcome::Pending}};
  Self{scope,count:c,count_observation_id,count_order,last_order:count_order,seen:BTreeSet::new(),frames:0,points:0,state}
 }
 /// Only complete frames. Partial BLE chunks and frame attribution belong to a separate transport layer.
 pub fn push(&mut self,scope:Scope,observation_id:u64,order:u64,raw:&[u8])->Outcome{
  if self.state!=Outcome::Pending{return self.state}
  if scope!=self.scope{self.state=Outcome::ScopeMismatch;return self.state}
  if observation_id==0||observation_id==self.count_observation_id||!self.seen.insert(observation_id){self.state=Outcome::DuplicateObservation;return self.state}
  if order<=self.count_order||order<=self.last_order{self.state=Outcome::Sequence;return self.state}
  self.last_order=order;
  let Count::Explicit(n)=self.count else{unreachable!()};
  if self.frames>=n as usize{self.state=Outcome::ExcessFrames;return self.state}
  let Ok(f)=parse_response(raw,0xbe,0x80)else{self.state=Outcome::OpaqueDetail;return self.state};
  if f.body.is_empty(){self.state=Outcome::EmptyDetail;return self.state}
  match point_count(f.body,self.scope.kind,self.scope.window){
   Ok(p) if self.points+p<=POINT_LIMIT=>{self.points+=p;self.frames+=1;}
   Ok(_)|Err(ShapeError::Limit)=>self.state=Outcome::Limit,
   Err(_)=>self.state=Outcome::OpaqueDetail
  }
  self.state
 }
 /// Finish only after caller has closed the bounded observation window.
 pub fn finish(&mut self)->Report{
  if self.state==Outcome::Pending{let Count::Explicit(n)=self.count else{unreachable!()};
   self.state=if n==0{Outcome::ExplicitZeroNoDetail}else if self.frames==0{Outcome::NoDetail}else if self.frames<n as usize{Outcome::Incomplete}else{Outcome::StructureMatched};
  }self.report()
 }
 pub fn cancel(&mut self)->Report{if self.state==Outcome::Pending{self.state=Outcome::Cancelled}self.report()}
 pub fn report(&self)->Report{Report{outcome:self.state,origin:self.scope.origin,count:self.count,frames:self.frames,points:self.points,task_count_satisfied:matches!(self.state,Outcome::StructureMatched|Outcome::ExplicitZeroNoDetail),full_semantics_proved:false,current_device_state_proved:false}}
}
#[cfg(test)]mod tests{
 use super::*;use ls16_protocol_core_v1::encode_frame;
 fn w()->Window{Window{start:0,end:1000}}
 fn scope()->Scope{Scope{session:1,generation:1,task:1,origin:Origin::Synthetic,kind:Kind::Activity,window:w()}}
 fn f(b:&[u8])->Vec<u8>{encode_frame(0xbe,0x80,b).unwrap()}
 fn task(n:u8)->SyncTask{SyncTask::new(scope(),1,1,Some(&f(&[2,1,n])))}
 fn points()->Vec<u8>{f(&[0,100,12,1,1,10,12,2,2,20,12,0])}
 #[test]fn count_absence_zero_and_other_tag(){assert_eq!(count_body(None,Kind::Activity),Count::Absent);assert_eq!(count_body(Some(&[]),Kind::Activity),Count::Empty);assert_eq!(count_body(Some(&[1,1,0]),Kind::Activity),Count::MissingTag);assert_eq!(count_body(Some(&[2,1,0]),Kind::Activity),Count::Explicit(0));}
 #[test]fn count_width_and_domain(){for n in 0..=255u8{assert_eq!(count_body(Some(&[2,1,n]),Kind::Activity),Count::Explicit(n.into()));}for bad in [&[2,0][..],&[2,2,1],&[2,1,1,2,1,1],&[7,1,0],&[2,4,0,0,0,128],&[2,5,0,0,0,0,0]]{assert_eq!(count_body(Some(bad),Kind::Activity),Count::Opaque)}}
 #[test]fn count_all_partial(){let b=[1,1,0,2,2,0,1,4,1,2];assert_eq!(count_body(Some(&b),Kind::Sport),Count::Explicit(0));assert_eq!(count_body(Some(&b),Kind::Activity),Count::Explicit(256));assert_eq!(count_body(Some(&b),Kind::Sleep),Count::MissingTag);}
 #[test]fn six_categories_synthetic(){for k in [Kind::Sport,Kind::Activity,Kind::Sleep,Kind::Heart,Kind::Stress,Kind::Spo2]{let mut b=vec![0,100];for field in k.fields(){b.extend([*field as u8,1])}assert_eq!(point_count(&b,k,w()),Ok(1));}}
 #[test]fn anchor_relative_not_previous(){let b=[0,100,12,0,1,10,12,1,2,20,12,2];assert_eq!(point_count(&b,Kind::Activity,Window{start:80,end:110}),Ok(3));}
 #[test]fn varint_errors(){for (b,e) in [(&[0,128][..],ShapeError::Truncated),(&[0,128,0],ShapeError::Noncanonical),(&[0,255,255,255,255,8],ShapeError::Overflow),(&[1,1,12,0],ShapeError::MissingAnchor),(&[0,1,2,2,12,1],ShapeError::IncompletePoint)]{assert_eq!(point_count(b,Kind::Activity,w()),Err(e));}}
 #[test]fn point_invalid_and_enum(){for v in 0..=127{let r=point_count(&[0,5,12,v],Kind::Activity,w());assert_eq!(r.is_ok(),v<=2)}for b in [&[0,1,12,1,12,1][..],&[0,1,13,1],&[0,1],&[12,1]]{assert!(point_count(b,Kind::Activity,w()).is_err())}assert_eq!(point_count(&[0,1,12,0,2,2,12,0],Kind::Activity,w()),Err(ShapeError::Overflow));}
 #[test]fn zero_no_detail_not_zero_samples(){let r=task(0).finish();assert_eq!(r.outcome,Outcome::ExplicitZeroNoDetail);assert!(r.task_count_satisfied&&!r.full_semantics_proved&&!r.current_device_state_proved);}
 #[test]fn zero_with_detail(){let mut t=task(0);assert_eq!(t.push(scope(),2,2,&points()),Outcome::ExcessFrames);}
 #[test]fn no_detail_and_incomplete(){assert_eq!(task(1).finish().outcome,Outcome::NoDetail);let mut t=task(2);t.push(scope(),2,2,&points());assert_eq!(t.finish().outcome,Outcome::Incomplete);}
 #[test]fn matched_frame_count_not_points(){let mut t=task(2);t.push(scope(),2,2,&points());t.push(scope(),3,3,&points());let r=t.finish();assert_eq!((r.outcome,r.frames,r.points),(Outcome::StructureMatched,2,6));assert!(!r.full_semantics_proved);assert!(r.task_count_satisfied);}
 #[test]fn identical_body_distinct_observations(){let mut t=task(2);assert_eq!(t.push(scope(),2,2,&points()),Outcome::Pending);assert_eq!(t.push(scope(),3,3,&points()),Outcome::Pending);assert_eq!(t.finish().outcome,Outcome::StructureMatched);}
 #[test]fn duplicate_id_not_duplicate_bytes(){let mut t=task(2);t.push(scope(),2,2,&points());assert_eq!(t.push(scope(),2,3,&points()),Outcome::DuplicateObservation);}
 #[test]fn count_observation_cannot_be_reused(){let mut t=task(1);assert_eq!(t.push(scope(),1,2,&points()),Outcome::DuplicateObservation);assert_eq!(SyncTask::new(scope(),0,1,Some(&f(&[2,1,1]))).finish().outcome,Outcome::ScopeMismatch);}
 #[test]fn order_and_scope(){for s in [Scope{session:2,..scope()},Scope{generation:2,..scope()},Scope{task:2,..scope()},Scope{kind:Kind::Heart,..scope()},Scope{origin:Origin::Historical,..scope()},Scope{window:Window{start:1,end:1000},..scope()}]{assert_eq!(task(1).push(s,2,2,&points()),Outcome::ScopeMismatch)}assert_eq!(task(1).push(scope(),2,1,&points()),Outcome::Sequence);let mut t=task(2);t.push(scope(),2,3,&points());assert_eq!(t.push(scope(),3,2,&points()),Outcome::Sequence);}
 #[test]fn malformed_empty_wrong_mode_opcode(){for raw in [&f(&[])[..],&[1,2,3],&encode_frame(0xbe,0x70,&[0,1,12,1]).unwrap(),&encode_frame(0xbf,0x80,&[0,1,12,1]).unwrap()]{let mut t=task(1);let r=t.push(scope(),2,2,raw);assert!(matches!(r,Outcome::OpaqueDetail|Outcome::EmptyDetail));assert_eq!(t.finish().outcome,r);}}
 #[test]fn terminal_and_cancel(){let mut t=task(1);t.push(scope(),2,2,&points());assert_eq!(t.finish().outcome,Outcome::StructureMatched);assert_eq!(t.push(scope(),3,3,&points()),Outcome::StructureMatched);let mut t=task(1);assert_eq!(t.cancel().outcome,Outcome::Cancelled);assert_eq!(t.finish().outcome,Outcome::Cancelled);}
 #[test]fn excess_before_finish(){let mut t=task(1);t.push(scope(),2,2,&points());assert_eq!(t.push(scope(),3,3,&points()),Outcome::ExcessFrames);}
 #[test]fn limits(){assert_eq!(task(129).finish().outcome,Outcome::Limit);let b=vec![0;BODY_LIMIT+1];assert_eq!(point_count(&b,Kind::Activity,w()),Err(ShapeError::Limit));let mut t=task(128);let mut b=vec![0,10,12,0];for _ in 0..63{b.extend([1,1,12,1]);}for i in 2..66{assert_eq!(t.push(scope(),i,i,&f(&b)),Outcome::Pending)}assert_eq!(t.push(scope(),66,66,&f(&b)),Outcome::Limit);}
 #[test]fn missing_count_terminal(){for (raw,out) in [(None,Outcome::CountAbsent),(Some(f(&[])),Outcome::CountEmpty),(Some(f(&[1,1,0])),Outcome::CountTagAbsent),(Some(vec![1]),Outcome::CountOpaque)]{let mut t=SyncTask::new(scope(),1,1,raw.as_deref());assert_eq!(t.finish().outcome,out);assert_eq!(t.push(scope(),2,2,&points()),out);}}
}
