//! H013: in-process virtual peripheral; NO Bluetooth, advertising, networking or physical adapter.
//! All logical state and events are artificial. Historical replay is a separate read-only view.
#![forbid(unsafe_code)]
use ls16_protocol_core_v1::{encode_frame,parse_mode,parse_response,unhex,HexPolicy};
use ls16_core_transport::{self as legacy,ReadTransport};
use ls16_ble_readiness_ble001::{self as gate,Context,Mode,Channel};
use sha2::{Digest,Sha256};
use serde_json::Value;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64,Ordering};
static INSTANCE_LEASE:AtomicU64=AtomicU64::new(1);
pub const HIST_SHA:&str="1d84bd1c7846ecb54b85048eb444c31009ab2939e4a2408f3a3480623eceb5a7";
pub const LAB_VERSION:&str="LAB.0.1.0";
pub const MAX_EVENTS:usize=64;
pub const MAX_READS:u32=128;
pub const MAX_CORPUS:usize=4*1024*1024;
pub fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd)]
pub enum Query{Model,Firmware,Battery,Brightness,Duration,Units,TimeFormat,BatteryState,LanguagesOpaque,MusicStorage,ProtocolVersion}
impl Query{
 pub const ALL:[Self;11]=[Self::Model,Self::Firmware,Self::Battery,Self::Brightness,Self::Duration,Self::Units,Self::TimeFormat,Self::BatteryState,Self::LanguagesOpaque,Self::MusicStorage,Self::ProtocolVersion];
 pub const SYNTH:[Self;8]=[Self::Model,Self::Firmware,Self::Battery,Self::Brightness,Self::Duration,Self::Units,Self::TimeFormat,Self::BatteryState];
 pub const REPLAY:[Self;9]=[Self::Battery,Self::Brightness,Self::Duration,Self::Units,Self::TimeFormat,Self::BatteryState,Self::LanguagesOpaque,Self::MusicStorage,Self::ProtocolVersion];
 pub fn request(self)->[u8;7]{let(op,s)=match self{
 Self::Model=>(3,0),Self::Firmware=>(3,7),Self::Battery=>(8,0),Self::Brightness=>(7,0),Self::Duration=>(0x25,0),Self::Units=>(0x0c,0),Self::TimeFormat=>(0x0f,1),Self::BatteryState=>(8,1),Self::LanguagesOpaque=>(0x0b,1),Self::MusicStorage=>(0x41,3),Self::ProtocolVersion=>(0x41,9)};
 [0x6f,op,0x70,1,0,s,0x8f]}
 pub fn from_request(raw:&[u8])->Result<Self,Fault>{
  parse_mode(raw,0x70).map_err(|_|Fault::BadRequest)?;
  Self::ALL.into_iter().find(|q|q.request().as_slice()==raw).ok_or(Fault::Unsupported)
 }
 fn from_legacy(q:legacy::Query)->Self{match q{legacy::Query::Model=>Self::Model,legacy::Query::Firmware=>Self::Firmware,legacy::Query::Battery=>Self::Battery}}
}
#[derive(Clone,Debug,Eq,PartialEq)]pub enum Datum{Text(String),Percent(u8),DurationRaw(u16),Metric(bool),Hour24(bool),BatteryState{percent:u8,charging:bool,saving:bool},Empty,Opaque}
#[derive(Clone,Debug,Eq,PartialEq)]pub enum Source{Synthetic{instance:u64,generation:u64},Historical{observation_id:String,response_sha256:String}}
#[derive(Clone,Debug,Eq,PartialEq)]pub struct Reading{pub query:Query,pub value:Datum,pub raw:Vec<u8>,pub source:Source}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Fault{BadRequest,Unsupported,Disconnected,Busy,WrongInstance,Stale,Clock,Limit,Range,Missing,Ambiguous,WrongChannel,Malformed,BadValue,MissingSelection,Integrity,IdentityReplayForbidden,WrongMode,HistoryStructure,EventOverflow}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Injection{None,Absent,Empty,Opaque,Ambiguous,WrongChannel,Truncated,WrongOpcode,WrongSelector,Stale,LinkLoss}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum EventKind{Button,Crown(i8),Touch{x:u16,y:u16},Vibration,DisplayTimeout,Battery(u8)}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub struct Event{pub context:Context,pub sequence:u64,pub at:u64,pub kind:EventKind}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub struct Settings{pub battery:u8,pub brightness:u8,pub duration:u16,pub metric:bool,pub hour24:bool,pub charging:bool,pub saving:bool}
impl Default for Settings{fn default()->Self{Self{battery:73,brightness:40,duration:10,metric:true,hour24:true,charging:false,saving:false}}}
impl Settings{fn valid(self)->bool{self.battery<=100&&self.brightness<=100&&(1..=600).contains(&self.duration)}}
fn decode(q:Query,body:&[u8])->Result<Datum,Fault>{
 if body.is_empty(){return Ok(Datum::Empty)}
 match(q,body){
  (Query::Model|Query::Firmware,[s,rest @ ..]) if *s==q.request()[5]&&!rest.is_empty()&&rest.len()<=64&&rest.iter().all(|b|b.is_ascii_alphanumeric()||*b==b'.')=>Ok(Datum::Text(String::from_utf8(rest.to_vec()).map_err(|_|Fault::BadValue)?)),
  (Query::Battery|Query::Brightness,[p]) if *p<=100=>Ok(Datum::Percent(*p)),
  (Query::Duration,[a,b])=>Ok(Datum::DurationRaw(u16::from_le_bytes([*a,*b]))),
  (Query::Units,[v]) if *v<=1=>Ok(Datum::Metric(*v==0)),
  (Query::TimeFormat,[1,1,v]) if (1..=2).contains(v)=>Ok(Datum::Hour24(*v==1)),
  (Query::BatteryState,[c,p,s]) if *c<=1&&*p<=100&&*s<=1=>Ok(Datum::BatteryState{percent:*p,charging:*c==1,saving:*s==1}),
  (Query::LanguagesOpaque,[_])=>Ok(Datum::Opaque),
  _=>Err(Fault::BadValue)
 }
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub struct Session{instance:u64,generation:u64,lease:u64}
impl Session{pub fn context(self)->Context{Context{campaign:self.instance,generation:self.generation,mode:Mode::Synthetic}}}
pub struct Peripheral{
 instance:u64,lease:u64,generation:u64,active:Option<Session>,clock:u64,reads:u32,settings:Settings,
 queue:VecDeque<Event>,sequence:u64,injection:Injection
}
impl Peripheral{
 pub fn new(instance:u64)->Result<Self,Fault>{if instance==0{return Err(Fault::Range)}let lease=INSTANCE_LEASE.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|x|x.checked_add(1)).map_err(|_|Fault::Limit)?;Ok(Self{instance,lease,generation:0,active:None,clock:0,reads:0,settings:Settings::default(),queue:VecDeque::new(),sequence:0,injection:Injection::None})}
 pub fn identity(&self)->String{format!("LABH013.{}",self.instance)}
 pub fn endpoint(&self)->String{format!("inprocess.h013.{}",self.instance)}
 pub fn clock(&self)->u64{self.clock}
 pub fn settings(&self)->Settings{self.settings}
 pub fn open(&mut self,mode:Mode)->Result<Session,Fault>{
  if mode!=Mode::Synthetic{return Err(Fault::WrongMode)}
  if self.active.is_some(){return Err(Fault::Busy)}
  self.generation=self.generation.checked_add(1).ok_or(Fault::Limit)?;
  let s=Session{instance:self.instance,generation:self.generation,lease:self.lease};self.active=Some(s);self.reads=0;self.queue.clear();self.sequence=0;self.injection=Injection::None;Ok(s)
 }
 fn check(&self,s:Session)->Result<(),Fault>{if s.instance!=self.instance||s.lease!=self.lease{return Err(Fault::WrongInstance)}match self.active{Some(a) if a==s=>Ok(()),Some(_)=>Err(Fault::Stale),None=>Err(Fault::Disconnected)}}
 pub fn close(&mut self,s:Session)->Result<(),Fault>{self.check(s)?;self.active=None;self.queue.clear();self.injection=Injection::None;Ok(())}
 pub fn advance(&mut self,seconds:u64)->Result<u64,Fault>{if seconds>86400{return Err(Fault::Limit)}self.clock=self.clock.checked_add(seconds).ok_or(Fault::Clock)?;Ok(self.clock)}
 // Local simulator control only: not a protocol SET, not writable through a client.
 pub fn set_lab_state(&mut self,settings:Settings)->Result<(),Fault>{if !settings.valid(){return Err(Fault::Range)}self.settings=settings;Ok(())}
 pub fn inject_next(&mut self,s:Session,f:Injection)->Result<(),Fault>{self.check(s)?;self.injection=f;Ok(())}
 pub fn emit(&mut self,s:Session,k:EventKind)->Result<(),Fault>{
  self.check(s)?;
  if matches!(k,EventKind::Touch{x,y} if x>=466||y>=466)||matches!(k,EventKind::Crown(v) if v==0||v.unsigned_abs()>10)||matches!(k,EventKind::Battery(v) if v>100){return Err(Fault::Range)}
  if self.queue.len()>=MAX_EVENTS{return Err(Fault::EventOverflow)}
  self.sequence=self.sequence.checked_add(1).ok_or(Fault::Limit)?;
  if let EventKind::Battery(v)=k{self.settings.battery=v}
  self.queue.push_back(Event{context:s.context(),sequence:self.sequence,at:self.clock,kind:k});
  Ok(())
 }
 pub fn pop_event(&mut self,s:Session)->Result<Option<Event>,Fault>{self.check(s)?;Ok(self.queue.pop_front())}
 fn body(&self,q:Query)->Result<Vec<u8>,Fault>{let a=self.settings;Ok(match q{
  Query::Model=>[&[0][..],self.identity().as_bytes()].concat(),Query::Firmware=>[&[7][..],LAB_VERSION.as_bytes()].concat(),
  Query::Battery=>vec![a.battery],Query::Brightness=>vec![a.brightness],Query::Duration=>a.duration.to_le_bytes().to_vec(),
  Query::Units=>vec![if a.metric{0}else{1}],Query::TimeFormat=>vec![1,1,if a.hour24{1}else{2}],
  Query::BatteryState=>vec![u8::from(a.charging),a.battery,u8::from(a.saving)],_=>return Err(Fault::Unsupported)
 })}
 pub fn read(&mut self,s:Session,request:&[u8])->Result<Reading,Fault>{
  self.check(s)?;let q=Query::from_request(request)?;
  if !Query::SYNTH.contains(&q){return Err(Fault::Unsupported)}
  if self.reads>=MAX_READS{return Err(Fault::Limit)}self.reads+=1;
  let inj=std::mem::replace(&mut self.injection,Injection::None);
  if inj==Injection::LinkLoss{self.close(s)?;return Err(Fault::Disconnected)}
  if inj==Injection::Absent{return Err(Fault::Missing)}
  let mut body=self.body(q)?;
  if inj==Injection::Empty{body.clear()}
  if inj==Injection::Opaque{body=vec![0xff,0xff,0xff,0xff,0xff]}
  if inj==Injection::WrongSelector{if !matches!(q,Query::Model|Query::Firmware){return Err(Fault::BadValue)}if let Some(x)=body.first_mut(){*x=255}}
  let op=if inj==Injection::WrongOpcode{q.request()[1]^0x80}else{q.request()[1]};
  let mut raw=encode_frame(op,0x80,&body).map_err(|_|Fault::Malformed)?;
  if inj==Injection::Truncated{raw.pop();}
  let actual=if inj==Injection::Stale{Context{generation:s.generation-1,..s.context()}}else{s.context()};
  let channel=if inj==Injection::WrongChannel{Channel::Event}else{Channel::Response};
  let validation=gate::validate_candidate(s.context(),actual,channel,inj!=Injection::Ambiguous,q.request()[1],&raw);
  let value=match validation{
   Ok(b)=>if inj==Injection::Opaque{Datum::Opaque}else{decode(q,b)?},
   Err(gate::CandidateError::Empty)=>Datum::Empty,
   Err(gate::CandidateError::Context)=>return Err(Fault::Stale),
   Err(gate::CandidateError::Channel)=>return Err(Fault::WrongChannel),
   Err(gate::CandidateError::Ambiguous)=>return Err(Fault::Ambiguous),
   Err(gate::CandidateError::Frame(_))=>return Err(Fault::Malformed)
  };
  Ok(Reading{query:q,value,raw,source:Source::Synthetic{instance:self.instance,generation:s.generation}})
 }
}
/// Adapter for the actual existing Rust ReadTransport trait. No silent selection.
pub struct Client<'a>{p:&'a mut Peripheral,s:Session}
impl<'a> Client<'a>{pub fn new(p:&'a mut Peripheral,s:Session)->Result<Self,Fault>{p.check(s)?;Ok(Self{p,s})}}
fn legacy_error(f:Fault)->legacy::ReadError{match f{Fault::Disconnected|Fault::Stale|Fault::WrongInstance=>legacy::ReadError::Disconnected,Fault::Unsupported|Fault::WrongMode|Fault::IdentityReplayForbidden=>legacy::ReadError::Unsupported,Fault::MissingSelection=>legacy::ReadError::MissingSelection,Fault::BadValue=>legacy::ReadError::BadValue,_=>legacy::ReadError::BadFrame}}
impl ReadTransport for Client<'_>{
 fn read(&mut self,q:legacy::Query)->Result<legacy::Reading,legacy::ReadError>{
  let r=self.p.read(self.s,&Query::from_legacy(q).request()).map_err(legacy_error)?;
  if matches!(r.value,Datum::Empty|Datum::Opaque){return Err(legacy::ReadError::BadValue)}
  let value=legacy::decode(q,&r.raw)?;
  Ok(legacy::Reading{query:q,raw:r.raw,value,source:legacy::Provenance::Synthetic})
 }
}
/// Explicit historical reader, never impersonates lab identity. No identity or personal GETs.
pub struct Archive{data:Value}
impl Archive{
 pub fn load(bytes:&[u8])->Result<Self,Fault>{
  if bytes.len()>MAX_CORPUS||hash(bytes)!=HIST_SHA{return Err(Fault::Integrity)}
  let data:Value=serde_json::from_slice(bytes.strip_prefix(&[0xef,0xbb,0xbf]).unwrap_or(bytes)).map_err(|_|Fault::Integrity)?;
  if data["schema"]!="ls16-replay-v1"||data["observations"].as_array().map(Vec::len)!=Some(225){return Err(Fault::Integrity)}
  Ok(Self{data})
 }
 pub fn selected(&self,q:Query,id:&str)->Result<Reading,Fault>{
  if matches!(q,Query::Model|Query::Firmware){return Err(Fault::IdentityReplayForbidden)}
  if !Query::REPLAY.contains(&q){return Err(Fault::Unsupported)}
  if id.is_empty()||id.len()>128{return Err(Fault::MissingSelection)}
  let a=self.data["observations"].as_array().ok_or(Fault::Integrity)?;
  let mut hits=a.iter().filter(|x|x["id"].as_str()==Some(id));
  let x=hits.next().ok_or(Fault::MissingSelection)?;
  if hits.next().is_some(){return Err(Fault::Ambiguous)}
  let tx=unhex(x["request_hex"].as_str().ok_or(Fault::Integrity)?,HexPolicy::StrictDigits).map_err(|_|Fault::Integrity)?;
  if tx!=q.request(){return Err(Fault::MissingSelection)}
  let raw=unhex(x["response_hex"].as_str().ok_or(Fault::Integrity)?,HexPolicy::StrictDigits).map_err(|_|Fault::Integrity)?;
  let digest=hash(&raw);if x["response_sha256"].as_str()!=Some(&digest){return Err(Fault::Integrity)}
  let f=parse_response(&raw,tx[1],0x80).map_err(|_|Fault::Malformed)?;
  let value=decode(q,f.body)?;
  Ok(Reading{query:q,value,raw,source:Source::Historical{observation_id:id.into(),response_sha256:digest}})
 }
 pub fn audit_aggregate(&self)->Result<(usize,usize,usize,usize),Fault>{
  // Independent review in the QA executable verifies counts by request group.

  let mut typed=0;let mut empty=0;let mut opaque=0;let mut rejected=0;
  for x in self.data["observations"].as_array().ok_or(Fault::Integrity)?{
   let tx=unhex(x["request_hex"].as_str().ok_or(Fault::Integrity)?,HexPolicy::StrictDigits).map_err(|_|Fault::Integrity)?;
   let q=match Query::from_request(&tx){Ok(q) if Query::REPLAY.contains(&q)=>q,_=>{rejected+=1;continue}};
   let r=self.selected(q,x["id"].as_str().ok_or(Fault::Integrity)?)?;
   match r.value{Datum::Empty=>empty+=1,Datum::Opaque=>opaque+=1,_=>typed+=1}
  }Ok((typed,empty,opaque,rejected))
 }
}
impl Archive{
 pub fn audit_groups(&self)->Result<Vec<(Query,usize,usize,usize)>,Fault>{
  let mut out=Vec::new();
  for q in Query::REPLAY{
   let mut t=0;let mut e=0;let mut o=0;
   for x in self.data["observations"].as_array().ok_or(Fault::Integrity)?{
    let tx=unhex(x["request_hex"].as_str().ok_or(Fault::Integrity)?,HexPolicy::StrictDigits).map_err(|_|Fault::Integrity)?;
    if tx!=q.request(){continue}
    let id=x["id"].as_str().ok_or(Fault::Integrity)?;
    let r=self.selected(q,id)?;
    if !matches!(&r.source,Source::Historical{observation_id,..} if observation_id==id){return Err(Fault::Integrity)}
    if q==Query::Battery{
     let mut c=ReplayClient::new(self);
     if c.read(legacy::Query::Battery)!=Err(legacy::ReadError::MissingSelection){return Err(Fault::Integrity)}
     c.select_battery(id);
     let v=c.read(legacy::Query::Battery).map_err(|_|Fault::Integrity)?;
     if v.raw!=r.raw||!matches!(v.source,legacy::Provenance::Historical{..})||c.read(legacy::Query::Model)!=Err(legacy::ReadError::Unsupported)||c.read(legacy::Query::Firmware)!=Err(legacy::ReadError::Unsupported){return Err(Fault::Integrity)}
     if self.selected(Query::Duration,id)!=Err(Fault::MissingSelection){return Err(Fault::Integrity)}
    }
    match r.value{Datum::Empty=>e+=1,Datum::Opaque=>o+=1,_=>t+=1}
   }
   out.push((q,t,e,o));
  }
  Ok(out)
 }
}
pub struct ReplayClient<'a>{archive:&'a Archive,battery_id:Option<String>}
impl<'a> ReplayClient<'a>{pub fn new(a:&'a Archive)->Self{Self{archive:a,battery_id:None}}pub fn select_battery(&mut self,id:&str){self.battery_id=Some(id.into())}}
impl ReadTransport for ReplayClient<'_>{
 fn read(&mut self,q:legacy::Query)->Result<legacy::Reading,legacy::ReadError>{
  if q!=legacy::Query::Battery{return Err(legacy::ReadError::Unsupported)}
  let id=self.battery_id.as_ref().ok_or(legacy::ReadError::MissingSelection)?;
  let r=self.archive.selected(Query::Battery,id).map_err(legacy_error)?;
  let Source::Historical{observation_id,response_sha256}=r.source else{return Err(legacy::ReadError::BadValue)};
  let value=legacy::decode(q,&r.raw)?;
  Ok(legacy::Reading{query:q,raw:r.raw,value,source:legacy::Provenance::Historical{observation_id,response_sha256}})
 }
}
/// Three-read scenario using the BLE-001 state machine, actual frame and identity validation.
/// Model and firmware are lab strings, not the physical LS16. Closure is simulated in-process.
pub fn strict_mock(instance:u64)->Result<gate::Report,Fault>{
 let mut p=Peripheral::new(instance)?;let s=p.open(Mode::Synthetic)?;let c=s.context();
 let mut g=gate::Gate::default();
 let pre=gate::Preconditions{owner_confirmed:true,exclusive_confirmed:true,target_confirmed:true,prior_session_closed:true,binary_verified:true,private_output_ready:true,no_competing_client:true,local_lock_held:true,stop_clear:true};
 let plan=gate::Plan{stage:gate::Stage::OneShot,duration:0,interval:0,overall_budget:120};
 if g.begin(c,plan,pre,None,0)!=Ok(gate::Action::MockOpen){return Err(Fault::Integrity)}
 let mut action=g.opened(c,1).map_err(|_|Fault::Integrity)?;
 for (i,q) in [Query::Model,Query::Firmware,Query::Battery].into_iter().enumerate(){
  let want=[gate::Query::Model,gate::Query::Firmware,gate::Query::Battery][i];
  if action!=gate::Action::MockRead(want){return Err(Fault::Integrity)}
  let r=p.read(s,&q.request())?;
  let ok=match q{Query::Model=>r.value==Datum::Text(p.identity()),Query::Firmware=>r.value==Datum::Text(LAB_VERSION.into()),Query::Battery=>matches!(r.value,Datum::Percent(_)),_=>false};
  action=g.reply(c,want,ok,2+i as u64).map_err(|_|Fault::Integrity)?;
 }
 if action!=gate::Action::MockClose{return Err(Fault::Integrity)}
 p.close(s)?;
 g.finish(gate::EndEvidence{context:c,close:gate::Close::Confirmed,process_exited:true,journal_verified:true,lock_released:true,pending_io:false},5).map_err(|_|Fault::Integrity)
}
/// H010 synthetic structure example: scope and packet count, never a real sensor measurement.
pub fn synthetic_history()->Result<ls16_history_contracts_h010::Report,Fault>{
 use ls16_history_contracts_h010::{Scope,Origin,Kind,Window,SyncTask,Outcome};
 let scope=Scope{session:1,generation:1,task:1,origin:Origin::Synthetic,kind:Kind::Activity,window:Window{start:0,end:1000}};
 let count=encode_frame(0xbe,0x80,&[2,1,1]).map_err(|_|Fault::HistoryStructure)?;
 let detail=encode_frame(0xbe,0x80,&[0,100,12,1,1,10,12,2]).map_err(|_|Fault::HistoryStructure)?;
 let mut t=SyncTask::new(scope,1,1,Some(&count));
 if t.push(scope,2,2,&detail)!=Outcome::Pending{return Err(Fault::HistoryStructure)}
 Ok(t.finish())
}
#[cfg(test)]mod tests{
 use super::*;
 fn connected()->(Peripheral,Session){let mut p=Peripheral::new(1).unwrap();let s=p.open(Mode::Synthetic).unwrap();(p,s)}
 fn read(p:&mut Peripheral,s:Session,q:Query)->Reading{p.read(s,&q.request()).unwrap()}
 #[test]fn unique_lab_identity(){let a=Peripheral::new(1).unwrap();let b=Peripheral::new(2).unwrap();assert_ne!(a.identity(),b.identity());assert_ne!(a.endpoint(),b.endpoint());assert!(!a.identity().contains("LS16002"));assert!(Peripheral::new(0).is_err());}
 #[test]fn explicit_mode_only(){let mut p=Peripheral::new(1).unwrap();assert_eq!(p.open(Mode::Physical),Err(Fault::WrongMode));assert_eq!(p.open(Mode::Historical),Err(Fault::WrongMode));assert!(p.open(Mode::Synthetic).is_ok());}
 #[test]fn generations(){let(mut p,s)=connected();assert_eq!(p.open(Mode::Synthetic),Err(Fault::Busy));p.close(s).unwrap();assert_eq!(p.read(s,&Query::Battery.request()),Err(Fault::Disconnected));let n=p.open(Mode::Synthetic).unwrap();assert_eq!(p.read(s,&Query::Battery.request()),Err(Fault::Stale));assert!(p.read(n,&Query::Battery.request()).is_ok());}
 #[test]fn isolated_instances(){let(mut p,s)=connected();let mut b=Peripheral::new(2).unwrap();let t=b.open(Mode::Synthetic).unwrap();p.set_lab_state(Settings{battery:2,..p.settings()}).unwrap();assert_eq!(read(&mut p,s,Query::Battery).value,Datum::Percent(2));assert_eq!(read(&mut b,t,Query::Battery).value,Datum::Percent(73));assert_eq!(b.read(s,&Query::Battery.request()),Err(Fault::WrongInstance));}
 #[test]fn same_logical_id_separate_leases(){let(mut a,s)=connected();let mut b=Peripheral::new(1).unwrap();let t=b.open(Mode::Synthetic).unwrap();assert_eq!(a.identity(),b.identity());assert_eq!(b.read(s,&Query::Battery.request()),Err(Fault::WrongInstance));assert_eq!(a.close(t),Err(Fault::WrongInstance));assert!(a.read(s,&Query::Battery.request()).is_ok());}
 #[test]fn invalid_fault_selector_not_numeric(){let(mut p,s)=connected();p.inject_next(s,Injection::WrongSelector).unwrap();assert_eq!(p.read(s,&Query::Duration.request()),Err(Fault::BadValue));}
 #[test]fn eight_get_shapes(){let(mut p,s)=connected();for q in Query::SYNTH{let r=read(&mut p,s,q);let f=parse_response(&r.raw,q.request()[1],0x80).unwrap();assert!(!f.body.is_empty());assert!(matches!(r.source,Source::Synthetic{instance:1,generation:1}));}}
 #[test]fn all_battery_values(){for n in 0..=100{let(mut p,s)=connected();p.set_lab_state(Settings{battery:n,..p.settings()}).unwrap();assert_eq!(read(&mut p,s,Query::Battery).value,Datum::Percent(n));}}
 #[test]fn ranges_and_endian(){let(mut p,s)=connected();let before=p.settings();assert_eq!(p.set_lab_state(Settings{battery:101,..before}),Err(Fault::Range));assert_eq!(p.settings(),before);p.set_lab_state(Settings{duration:300,brightness:100,metric:false,hour24:false,charging:true,saving:true,..before}).unwrap();assert_eq!(read(&mut p,s,Query::Duration).value,Datum::DurationRaw(300));assert_eq!(read(&mut p,s,Query::Units).value,Datum::Metric(false));assert_eq!(read(&mut p,s,Query::TimeFormat).value,Datum::Hour24(false));assert_eq!(read(&mut p,s,Query::BatteryState).value,Datum::BatteryState{percent:73,charging:true,saving:true});}
 #[test]fn unsupported_no_fallback(){let(mut p,s)=connected();for q in [Query::LanguagesOpaque,Query::MusicStorage,Query::ProtocolVersion]{assert_eq!(p.read(s,&q.request()),Err(Fault::Unsupported))}}
 #[test]fn deny_set_and_unknown(){let(mut p,s)=connected();for mode in 0..=255u8{if mode==0x70{continue}let mut r=Query::Battery.request();r[2]=mode;assert_eq!(p.read(s,&r),Err(Fault::BadRequest));}let mut r=Query::Battery.request();r[5]=9;assert_eq!(p.read(s,&r),Err(Fault::Unsupported));}
 #[test]fn absent_empty_opaque_zero_separate(){let(mut p,s)=connected();p.inject_next(s,Injection::Absent).unwrap();assert_eq!(p.read(s,&Query::Battery.request()),Err(Fault::Missing));p.inject_next(s,Injection::Empty).unwrap();assert_eq!(read(&mut p,s,Query::Battery).value,Datum::Empty);p.inject_next(s,Injection::Opaque).unwrap();assert_eq!(read(&mut p,s,Query::Battery).value,Datum::Opaque);p.set_lab_state(Settings{battery:0,..p.settings()}).unwrap();assert_eq!(read(&mut p,s,Query::Battery).value,Datum::Percent(0));}
 #[test]fn injected_failures_once(){for (f,e) in [(Injection::Ambiguous,Fault::Ambiguous),(Injection::WrongChannel,Fault::WrongChannel),(Injection::Truncated,Fault::Malformed),(Injection::WrongOpcode,Fault::Malformed),(Injection::WrongSelector,Fault::BadValue),(Injection::Stale,Fault::Stale)]{let(mut p,s)=connected();p.inject_next(s,f).unwrap();assert_eq!(p.read(s,&Query::Model.request()),Err(e));assert!(p.read(s,&Query::Model.request()).is_ok());}}
 #[test]fn link_loss_revokes_session(){let(mut p,s)=connected();p.emit(s,EventKind::Button).unwrap();p.inject_next(s,Injection::LinkLoss).unwrap();assert_eq!(p.read(s,&Query::Battery.request()),Err(Fault::Disconnected));assert_eq!(p.pop_event(s),Err(Fault::Disconnected));let t=p.open(Mode::Synthetic).unwrap();assert_eq!(p.pop_event(t),Ok(None));}
 #[test]fn event_order_and_channel(){let(mut p,s)=connected();p.emit(s,EventKind::Button).unwrap();p.advance(5).unwrap();p.emit(s,EventKind::Touch{x:465,y:0}).unwrap();p.emit(s,EventKind::Battery(42)).unwrap();let r=read(&mut p,s,Query::Battery);assert_eq!(r.value,Datum::Percent(42));for i in 1..=3{let e=p.pop_event(s).unwrap().unwrap();assert_eq!(e.context,s.context());assert_eq!(e.sequence,i);assert_eq!(e.at,if i==1{0}else{5});}assert_eq!(p.pop_event(s),Ok(None));}
 #[test]fn event_limits(){let(mut p,s)=connected();assert_eq!(p.emit(s,EventKind::Touch{x:466,y:0}),Err(Fault::Range));assert_eq!(p.emit(s,EventKind::Battery(101)),Err(Fault::Range));assert_eq!(p.emit(s,EventKind::Crown(0)),Err(Fault::Range));for _ in 0..MAX_EVENTS{p.emit(s,EventKind::Vibration).unwrap()}assert_eq!(p.emit(s,EventKind::Button),Err(Fault::EventOverflow));assert_eq!(p.advance(86401),Err(Fault::Limit));}
 #[test]fn read_cap(){let(mut p,s)=connected();for _ in 0..MAX_READS{read(&mut p,s,Query::Battery);}assert_eq!(p.read(s,&Query::Battery.request()),Err(Fault::Limit));}
 #[test]fn real_client_trait(){let(mut p,s)=connected();let id=p.identity();let mut c=Client::new(&mut p,s).unwrap();let t:&mut dyn ReadTransport=&mut c;assert_eq!(t.read(legacy::Query::Model).unwrap().value,legacy::Datum::Text(id));assert_eq!(t.read(legacy::Query::Firmware).unwrap().value,legacy::Datum::Text(LAB_VERSION.into()));assert_eq!(t.read(legacy::Query::Battery).unwrap().value,legacy::Datum::Percent(73));}
 #[test]fn trait_refuses_empty_opaque(){let(mut p,s)=connected();for f in [Injection::Empty,Injection::Opaque]{p.inject_next(s,f).unwrap();assert_eq!(Client::new(&mut p,s).unwrap().read(legacy::Query::Battery),Err(legacy::ReadError::BadValue));}}
 #[test]fn no_archive_fabrication(){assert!(matches!(Archive::load(b"{}"),Err(Fault::Integrity)));assert!(matches!(Archive::load(&vec![0;MAX_CORPUS+1]),Err(Fault::Integrity)));}
 #[test]fn policy_integration(){for i in 1..=32{let r=strict_mock(i).unwrap();assert_eq!(r.phase,gate::Phase::Closed);assert!(r.initialized&&r.reads==3&&!r.fresh_physical_data);}}
 #[test]fn history_integration(){let r=synthetic_history().unwrap();assert_eq!(r.outcome,ls16_history_contracts_h010::Outcome::StructureMatched);assert_eq!((r.frames,r.points),(1,2));assert!(!r.full_semantics_proved&&!r.current_device_state_proved);}
}
