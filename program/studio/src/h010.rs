use super::*;
use ls16_history_contracts_h010 as h010;
use ls16_protocol_core_v1::{parse_mode,encode_frame};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum HistoryCheck{NotActivity,Unverified,ContextUnavailable,StructureMatched,EmptyDetail,Unresolved}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum HistoryDemo{Matched,Zero,Absent,EmptyCount,MissingTag,OpaqueCount,NoDetail,Incomplete,EmptyDetail,OpaqueDetail,Duplicate,Cancelled}
impl History{
 /// Redacted structural result only. No historical values, timestamps, IDs or point counts escape.
 pub fn h010_check(&self,i:usize)->HistoryCheck{
  use HistoryCheck::*;
  let Ok(detail)=self.reading(i)else{return ContextUnavailable};
  if !ls16_protocol_history_v4::is_activity(detail.request()){return NotActivity}
  if !self.archive.pinned(){return Unverified}
  let Ok(count)=self.archive.activity_context(&detail)else{return ContextUnavailable};
  // The pinned archive transport has checked unique preceding same-capture and exact window.
  // H010 additionally requires adjacency in the original request order.
  let transport::Source::Historical{observation_id:count_id,..}=count.source()else{return ContextUnavailable};
  let Some(rows)=self.data["observations"].as_array()else{return ContextUnavailable};
  let Some((ci,cr))=rows.iter().enumerate().find(|(_,r)|r["id"].as_str()==Some(count_id.as_str()))else{return ContextUnavailable};
  let (Some(co),Some(do_))=(cr["request_index"].as_u64(),rows[i]["request_index"].as_u64())else{return ContextUnavailable};
  if co.checked_add(1)!=Some(do_)||ci==i||!ls16_protocol_history_v4::same_window(detail.request(),count.request()){return ContextUnavailable}
  let Ok(f)=parse_mode(detail.request(),0x70)else{return Unresolved};
  // Exact 11-byte request layout already checked by is_activity above.
  let (Ok(start),Ok(end))=(f.body[3..7].try_into(),f.body[7..11].try_into())else{return Unresolved};
  let window=h010::Window{start:u32::from_le_bytes(start),end:u32::from_le_bytes(end)};
  let (Some(count_order),Some(detail_order))=(co.checked_add(1),do_.checked_add(1))else{return ContextUnavailable};
  // Local, one-shot task namespace, not evidence of an authenticated historical BLE session.
  let scope=h010::Scope{session:ci as u64+1,generation:1,task:i as u64+1,origin:h010::Origin::Historical,kind:h010::Kind::Activity,window};
  let mut task=h010::SyncTask::new(scope,ci as u64+1,count_order,Some(count.response()));
  task.push(scope,i as u64+1,detail_order,detail.response());
  match task.finish().outcome{
   h010::Outcome::StructureMatched if self.archive.decode(&detail).is_ok_and(|d|matches!(d.value,ls16_protocol_extended::Value::PrivateActivity(_)))=>StructureMatched,
   h010::Outcome::EmptyDetail=>EmptyDetail,
   _=>Unresolved
  }
 }
}
impl Controller{
 /// A synchronous, bounded lab fixture attached to the current virtual session.
 /// No GET/SET, transport, health measurement, historical data or model mutation.
 pub fn history_demo(&mut self,demo:HistoryDemo)->Result<h010::Report,String>{
  use HistoryDemo::*;
  self.virtual_only()?;let t=self.token()?;
  let (instance,generation)=self.studio.session_identity(t).map_err(debug)?;
  self.history_task_seq=self.history_task_seq.checked_add(1).ok_or("Limite de tarefas H010")?;
  let scope=h010::Scope{session:instance,generation,task:self.history_task_seq,origin:h010::Origin::Synthetic,kind:h010::Kind::Activity,window:h010::Window{start:0,end:1000}};
  let frame=|b:&[u8]|encode_frame(0xbe,0x80,b).map_err(debug);
  let count=match demo{
   Absent=>None,
   EmptyCount=>Some(frame(&[])?),
   MissingTag=>Some(frame(&[1,1,0])?),
   OpaqueCount=>Some(frame(&[2,0])?),
   Zero=>Some(frame(&[2,1,0])?),
   Matched|Incomplete|Duplicate=>Some(frame(&[2,1,2])?),
   _=>Some(frame(&[2,1,1])?)
  };
  let mut task=h010::SyncTask::new(scope,1,1,count.as_deref());
  if matches!(demo,Matched|Incomplete|Duplicate){
   task.push(scope,2,2,&frame(&[0,100,12,0,1,10,12,2])?);
  }
  match demo{
   Matched=>{task.push(scope,3,3,&frame(&[0,120,12,1])?);},
   Duplicate=>{task.push(scope,2,3,&frame(&[0,120,12,1])?);},
   EmptyDetail=>{task.push(scope,2,2,&frame(&[])?);},
   OpaqueDetail=>{task.push(scope,2,2,&frame(&[0,100,12,3])?);},
   Cancelled=>return Ok(task.cancel()),
   _=>{}
  }
  Ok(task.finish())
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 use h010::{Outcome,Count,Origin};
 fn corpus()->Vec<u8>{std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../H002_H003_RESULTS/H003_REPLAY_PRIVATE.json")).unwrap()}
 #[test]#[ignore = "requires local private capture; never distributed"]fn pinned_pairs_only_are_structurally_matched(){
  let h=History::from_bytes(&corpus()).unwrap();let mut matched=0;
  for i in 0..h.labels().len(){
   let r=h.reading(i).unwrap();let result=h.h010_check(i);
   if ls16_protocol_history_v4::is_activity(r.request()){
    assert_eq!(result,HistoryCheck::StructureMatched);matched+=1;
    assert!(format!("{result:?}").len()<40);
   }else{assert_eq!(result,HistoryCheck::NotActivity)}
  }
  assert_eq!(matched,3);assert_eq!(h.h010_check(225),HistoryCheck::ContextUnavailable);
 }
 #[test]#[ignore = "requires local private capture; never distributed"]fn unpinned_never_promotes_activity(){
  let mut bytes=corpus();bytes.push(b'\n');let h=History::from_bytes(&bytes).unwrap();let mut rejected=0;
  for i in 0..h.labels().len(){
   if ls16_protocol_history_v4::is_activity(h.reading(i).unwrap().request()){
    assert_eq!(h.h010_check(i),HistoryCheck::Unverified);rejected+=1;
   }
  }
  assert_eq!(rejected,3);
 }
 #[test]fn demo_preserves_count_and_frame_distinctions(){
  use HistoryDemo::*;
  let mut c=Controller::default();c.connect().unwrap();let before=c.studio.settings().unwrap();let mask=c.studio.screen_mask().unwrap();let now=c.studio.device().now();let samples=c.studio.device().samples().len();
  for (demo,outcome,count,frames,points) in [
   (Matched,Outcome::StructureMatched,Count::Explicit(2),2,3),
   (Zero,Outcome::ExplicitZeroNoDetail,Count::Explicit(0),0,0),
   (Absent,Outcome::CountAbsent,Count::Absent,0,0),
   (EmptyCount,Outcome::CountEmpty,Count::Empty,0,0),
   (MissingTag,Outcome::CountTagAbsent,Count::MissingTag,0,0),
   (OpaqueCount,Outcome::CountOpaque,Count::Opaque,0,0),
   (NoDetail,Outcome::NoDetail,Count::Explicit(1),0,0),
   (Incomplete,Outcome::Incomplete,Count::Explicit(2),1,2),
   (EmptyDetail,Outcome::EmptyDetail,Count::Explicit(1),0,0),
   (OpaqueDetail,Outcome::OpaqueDetail,Count::Explicit(1),0,0),
   (Duplicate,Outcome::DuplicateObservation,Count::Explicit(2),1,2),
   (Cancelled,Outcome::Cancelled,Count::Explicit(1),0,0)
  ]{
   let r=c.history_demo(demo).unwrap();
   assert_eq!((r.outcome,r.count,r.frames,r.points),(outcome,count,frames,points));
   assert_eq!(r.origin,Origin::Synthetic);assert!(!r.full_semantics_proved&&!r.current_device_state_proved);
   assert_eq!(r.task_count_satisfied,matches!(demo,Matched|Zero));
  }
  assert_eq!(c.studio.settings().unwrap(),before);assert_eq!(c.studio.screen_mask().unwrap(),mask);assert_eq!(c.studio.device().now(),now);assert_eq!(c.studio.device().samples().len(),samples);
 }
 #[test]fn demo_fences_revoked_and_replay_session(){
  let mut c=Controller::default();assert!(c.history_demo(HistoryDemo::Matched).is_err());
  c.connect().unwrap();assert!(c.history_demo(HistoryDemo::Matched).is_ok());
  c.studio.disconnect();c.studio.connect().unwrap();assert!(c.history_demo(HistoryDemo::Matched).is_err());
  c.disconnect().unwrap();c.connect().unwrap();assert!(c.history_demo(HistoryDemo::Matched).is_ok());
  c.switch(Mode::Replay);assert!(c.history_demo(HistoryDemo::Matched).is_err());
 }
}
