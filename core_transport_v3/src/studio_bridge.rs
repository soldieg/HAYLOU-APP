//! Adapter of the actual Studio model, not a second simulated device.
use super::*;
use ls16_device_model::studio::{Studio,Session,StudioError,PacketFault};
use ls16_core_transport::Query;
use extended::{ScreenGet,ScreenState};
use ls16_protocol_model::Kind;
use ls16_protocol_core_v1::encode_frame;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum StudioFault{Unauthorized,Offline,Pending,Timeout,Malformed,Invalid,Other}
fn fault(e:StudioError)->Fault{Fault::Studio(match e{
 StudioError::Unauthorized=>StudioFault::Unauthorized,StudioError::Offline=>StudioFault::Offline,
 StudioError::Pending=>StudioFault::Pending,StudioError::Timeout=>StudioFault::Timeout,
 StudioError::Malformed=>StudioFault::Malformed,StudioError::Invalid=>StudioFault::Invalid,_=>StudioFault::Other
})}
pub struct StudioRead<'a>{studio:&'a mut Studio,session:Session,fault:Option<PacketFault>}
impl<'a> StudioRead<'a>{
 pub fn new(studio:&'a mut Studio,session:Session)->Self{Self{studio,session,fault:None}}
 /// Existing Studio fault injection, only on the already modeled legacy GETs.
 pub fn with_fault(studio:&'a mut Studio,session:Session,fault:PacketFault)->Self{Self{studio,session,fault:Some(fault)}}
}
impl ReadTransport for StudioRead<'_>{
 fn read(&mut self,r:Request<'_>)->Result<Reading,Fault>{
  parse_mode(r.bytes,0x70).map_err(Fault::MalformedRequest)?;
  if r.selection.is_some(){return Err(Fault::UnexpectedSelection)}
  let (instance,generation)=self.studio.session_identity(self.session).map_err(fault)?;
  let response=if let Some(q)=Query::ALL.into_iter().find(|q|q.request()==r.bytes){
   self.studio.read(q,self.fault.take()).map_err(fault)?.raw
  }else{
   if self.fault.is_some(){return Err(Fault::Unsupported)}
   if let Some(q)=ScreenGet::classify(r.bytes){
    let s=self.studio.settings().map_err(fault)?;
    ScreenState::new(s.brightness,u16::from(s.display_secs),self.studio.screen_mask().map_err(fault)?).map_err(Fault::Decode)?.response(q)
   }else{
    let k=ls16_protocol_model::classify(r.bytes);
    let s=match k{Some(Kind::Units|Kind::TimeFormat)=>self.studio.settings().map_err(fault)?,_=>return Err(Fault::Unsupported)};
    let body=if k==Some(Kind::Units){vec![if s.metric{0}else{1}]}else{vec![1,1,if s.hour24{1}else{2}]};
    encode_frame(r.bytes[1],0x80,&body).map_err(Fault::MalformedResponse)?
   }
  };
  // Re-check current identity before exposing even a successfully parsed frame.
  if self.studio.session_identity(self.session).map_err(fault)?!=(instance,generation){return Err(Fault::Studio(StudioFault::Unauthorized))}
  let frame=parse_response(&response,r.bytes[1],0x80).map_err(Fault::MalformedResponse)?;
  let wire=if frame.body.is_empty(){Wire::Empty}else{Wire::Payload};
  Ok(Reading{request:r.bytes.to_vec(),response,source:Source::StudioSynthetic{instance,generation},wire})
 }
}

#[cfg(test)]
mod studio_bridge_tests {
 use super::*;
 use ls16_device_model::studio::{Studio,PacketFault,TransactionFault};
 use ls16_protocol_extended::{ScreenGet,ScreenState};
 use ls16_protocol_model::{Kind,DYNAMIC};
 fn read(s:&mut Studio,t:ls16_device_model::studio::Session,tx:&[u8])->Result<Reading,Fault>{
  StudioRead::new(s,t).read(Request{bytes:tx,selection:None})
 }
 #[test] fn ten_exact_gets_follow_same_state(){
  let mut s=Studio::default();let t=s.connect().unwrap();s.full_access(t,true,30).unwrap();
  let mut settings=s.settings().unwrap();settings.brightness=33;settings.display_secs=15;settings.metric=false;settings.hour24=false;
  s.apply_screen(t,settings,(1<<14)|(1<<24),None).unwrap();s.set_charge(42).unwrap();
  let (instance,generation)=s.session_identity(t).unwrap();let origin=Source::StudioSynthetic{instance,generation};
  let screen=ScreenState::new(33,15,(1<<14)|(1<<24)).unwrap();
  let mut all:Vec<_>=DYNAMIC.into_iter().map(|k|k.request().unwrap()).collect();
  all.extend([ScreenGet::Mask,ScreenGet::Raise,ScreenGet::Aod].map(ScreenGet::request));
  assert_eq!(all.iter().collect::<BTreeSet<_>>().len(),10);
  for tx in all {
   let r=read(&mut s,t,&tx).unwrap();assert_eq!(r.source(),&origin);assert_eq!(r.request(),tx);assert_eq!(r.wire(),Wire::Payload);
   assert!(extended::interpret(r.request(),r.response()).is_ok());
   if let Some(q)=ScreenGet::classify(&tx){assert_eq!(r.response(),screen.response(q))}
   else if tx==Kind::Battery.request().unwrap(){assert_eq!(&r.response()[5..6],&[42])}
   else if tx==Kind::Units.request().unwrap(){assert_eq!(&r.response()[5..6],&[1])}
   else if tx==Kind::TimeFormat.request().unwrap(){assert_eq!(&r.response()[5..8],&[1,1,2])}
   else {let q=ls16_core_transport::Query::ALL.into_iter().find(|q|q.request()==tx).unwrap();assert_eq!(r.response(),s.device().read(q).unwrap().raw);}
  }
 }
 #[test] fn request_and_source_are_strict(){
  let mut s=Studio::default();let t=s.connect().unwrap();let tx=Kind::Battery.request().unwrap();
  let mut a=StudioRead::new(&mut s,t);
  assert_eq!(a.read(Request{bytes:&tx,selection:Some("historical")}),Err(Fault::UnexpectedSelection));
  let mut bad=tx;bad[2]=0x71;assert_eq!(a.read(Request{bytes:&bad,selection:None}),Err(Fault::MalformedRequest(FrameError::Mode)));
  let bad=Kind::BatteryState.request().unwrap();assert_eq!(a.read(Request{bytes:&bad,selection:None}),Err(Fault::Unsupported));
  let r=a.read(Request{bytes:&tx,selection:None}).unwrap();let archive=Archive::from_bytes(&serde_json::to_vec(&json!({"schema":"ls16-replay-v1","observations":[{"id":"fixture","request_hex":ls16_protocol_core_v1::hex(&tx),"response_hex":ls16_protocol_core_v1::hex(r.response()),"response_sha256":digest(r.response())}]})).unwrap()).unwrap();
  assert_eq!(archive.decode(&r),Err(Fault::WrongSource));
 }
 #[test] fn identity_is_revoked_and_namespace_distinct(){
  let mut s=Studio::default();let t=s.connect().unwrap();let tx=Kind::Battery.request().unwrap();
  let first=read(&mut s,t,&tx).unwrap();
  let mut other=Studio::default();let t2=other.connect().unwrap();
  assert_eq!(read(&mut other,t,&tx),Err(Fault::Studio(StudioFault::Unauthorized)));
  assert_ne!(first.source(),read(&mut other,t2,&tx).unwrap().source());
  s.disconnect();assert_eq!(read(&mut s,t,&tx),Err(Fault::Studio(StudioFault::Unauthorized)));
  let next=s.connect().unwrap();assert_eq!(read(&mut s,t,&tx),Err(Fault::Studio(StudioFault::Unauthorized)));
  assert_ne!(first.source(),read(&mut s,next,&tx).unwrap().source());
  if let Source::StudioSynthetic{instance,generation}=first.source(){assert_ne!(first.source(),&Source::Synthetic{instance:*instance,generation:*generation})}else{panic!("wrong source")}
 }
 #[test] fn pending_settings_do_not_leak_but_battery_remains_available(){
  let mut s=Studio::default();let t=s.connect().unwrap();s.full_access(t,true,30).unwrap();
  let settings=s.settings().unwrap();assert!(s.apply(t,settings,Some(TransactionFault::TimeoutAfterCommit)).is_err());
  for q in ScreenGet::ALL{assert_eq!(read(&mut s,t,&q.request()),Err(Fault::Studio(StudioFault::Pending)))}
  for k in [Kind::Units,Kind::TimeFormat]{assert_eq!(read(&mut s,t,&k.request().unwrap()),Err(Fault::Studio(StudioFault::Pending)))}
  assert!(read(&mut s,t,&Kind::Battery.request().unwrap()).is_ok());s.reconcile(t).unwrap();
  assert!(read(&mut s,t,&ScreenGet::Mask.request()).is_ok());
 }
 #[test] fn existing_packet_faults_keep_outcomes(){
  let mut s=Studio::default();let t=s.connect().unwrap();let tx=Kind::Battery.request().unwrap();
  for (inj,expected) in [(PacketFault::Timeout,StudioFault::Timeout),(PacketFault::Truncated,StudioFault::Malformed),(PacketFault::BadFooter,StudioFault::Malformed),(PacketFault::WrongOpcode,StudioFault::Malformed),(PacketFault::Disconnect,StudioFault::Offline)]{
   let mut a=StudioRead::with_fault(&mut s,t,inj);
   assert_eq!(a.read(Request{bytes:&tx,selection:None}),Err(Fault::Studio(expected)));
  }
  assert_eq!(read(&mut s,t,&tx),Err(Fault::Studio(StudioFault::Unauthorized)));
 }
}
