//! BLE-001 laboratory state machine: NO radio or physical authorization.
#![forbid(unsafe_code)]
use ls16_protocol_core_v1::{parse_response,Error as FrameError};
use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Mode{Synthetic,Historical,Physical}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Stage{OneShot,Monitor}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub struct Context{pub campaign:u64,pub generation:u64,pub mode:Mode}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Preconditions{
 pub owner_confirmed:bool,pub exclusive_confirmed:bool,pub target_confirmed:bool,
 pub prior_session_closed:bool,pub binary_verified:bool,pub private_output_ready:bool,
 pub no_competing_client:bool,pub local_lock_held:bool,pub stop_clear:bool,
}
impl Preconditions{fn all(self)->bool{
 self.owner_confirmed&&self.exclusive_confirmed&&self.target_confirmed&&self.prior_session_closed&&self.binary_verified&&self.private_output_ready&&self.no_competing_client&&self.local_lock_held&&self.stop_clear
}}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct PriorOneShot{pub context:Context,pub finished_at:u64,pub identity_ok:bool,pub journal_verified:bool,pub close_confirmed:bool,pub process_exited:bool}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub struct Plan{pub stage:Stage,pub duration:u64,pub interval:u64,pub overall_budget:u64}
impl Plan{pub fn valid(self)->bool{match self.stage{
 Stage::OneShot=>self.duration==0&&self.interval==0&&(30..=300).contains(&self.overall_budget),
 Stage::Monitor=>(60..=3600).contains(&self.duration)&&(30..=600).contains(&self.interval)&&self.interval<=self.duration&&self.overall_budget>=self.duration&&self.overall_budget<=3900
}}}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Fault{PhysicalNotAvailable,Precondition,InvalidPlan,Context,StaleEvidence,Busy,Clock,WrongPhase,Identity,Protocol,Storage,UncertainTransport,LinkLoss,Watchdog,Stop,Duration,Limit}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Query{Model,Firmware,Battery}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Phase{Idle,Opening,Reading,Monitoring,Closing,Closed,Quarantined}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Close{Confirmed,NotOpened,Uncertain}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Action{None,MockOpen,MockRead(Query),RequestStop,MockClose}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct EndEvidence{pub context:Context,pub close:Close,pub process_exited:bool,pub journal_verified:bool,pub lock_released:bool,pub pending_io:bool}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Report{pub phase:Phase,pub reason:Option<Fault>,pub reads:u32,pub initialized:bool,pub fresh_physical_data:bool,pub may_start_new_mock:bool}
pub struct Gate{
 phase:Phase,context:Option<Context>,plan:Option<Plan>,last:u64,started:u64,
 monitor_start:Option<u64>,last_battery:u64,pending:Option<Query>,reads:u32,opened:bool,
 reason:Option<Fault>,used:BTreeMap<u64,u64>
}
impl Default for Gate{fn default()->Self{Self{phase:Phase::Idle,context:None,plan:None,last:0,started:0,monitor_start:None,last_battery:0,pending:None,reads:0,opened:false,reason:None,used:BTreeMap::new()}}}
impl Gate{
 pub fn report(&self)->Report{Report{phase:self.phase,reason:self.reason,reads:self.reads,initialized:self.reads>=3,fresh_physical_data:false,may_start_new_mock:matches!(self.phase,Phase::Idle|Phase::Closed)}}
 fn time(&mut self,now:u64)->Result<(),Fault>{if now<self.last{return Err(Fault::Clock)}self.last=now;Ok(())}
 fn context(&self,c:Context)->Result<(),Fault>{if self.context!=Some(c){return Err(Fault::Context)}Ok(())}
 pub fn begin(&mut self,c:Context,p:Plan,g:Preconditions,prior:Option<PriorOneShot>,now:u64)->Result<Action,Fault>{
  if c.mode==Mode::Physical{return Err(Fault::PhysicalNotAvailable)}
  if !matches!(self.phase,Phase::Idle|Phase::Closed){return Err(Fault::Busy)}
  if !p.valid(){return Err(Fault::InvalidPlan)}
  if !g.all(){return Err(Fault::Precondition)}
  if c.campaign==0||c.generation==0||self.used.get(&c.campaign).is_some_and(|n|c.generation<=*n){return Err(Fault::Context)}
  if p.stage==Stage::Monitor{
   let a=prior.ok_or(Fault::StaleEvidence)?;
   if a.context.generation==0||a.context.mode!=c.mode||a.context.campaign!=c.campaign||a.context.generation>=c.generation||a.finished_at>now||now-a.finished_at>86400||!a.identity_ok||!a.journal_verified||!a.close_confirmed||!a.process_exited{return Err(Fault::StaleEvidence)}
  }
  if self.used.len()>=128&&!self.used.contains_key(&c.campaign){return Err(Fault::Limit)}
  self.time(now)?;self.context=Some(c);self.plan=Some(p);self.used.insert(c.campaign,c.generation);self.phase=Phase::Opening;self.started=now;self.monitor_start=None;self.pending=None;self.reads=0;self.opened=false;self.reason=None;Ok(Action::MockOpen)
 }
 pub fn opened(&mut self,c:Context,now:u64)->Result<Action,Fault>{
  self.context(c)?;if self.phase!=Phase::Opening{return Err(Fault::WrongPhase)}self.time(now)?;
  self.opened=true;
  if now-self.started>=self.plan.unwrap().overall_budget{return Ok(self.close(Fault::Watchdog))}
  self.phase=Phase::Reading;self.pending=Some(Query::Model);Ok(Action::MockRead(Query::Model))
 }
 /// identity_ok is a mock assertion, not an identity decoder.
 pub fn reply(&mut self,c:Context,q:Query,identity_ok:bool,now:u64)->Result<Action,Fault>{
  self.context(c)?;if self.phase!=Phase::Reading||self.pending!=Some(q){return Err(Fault::WrongPhase)}self.time(now)?;
  self.pending=None;
  if now-self.started>=self.plan.unwrap().overall_budget{return Ok(self.close(Fault::Watchdog))}
  if self.monitor_start.is_some_and(|t|now-t>=self.plan.unwrap().duration){return Ok(self.close(Fault::Duration))}
  if !identity_ok{return Ok(self.close(if q==Query::Battery{Fault::Protocol}else{Fault::Identity}))}
  self.reads+=1;
  if self.reads>=128{return Ok(self.close(Fault::Limit))}
  match q{
   Query::Model=>{self.pending=Some(Query::Firmware);Ok(Action::MockRead(Query::Firmware))}
   Query::Firmware=>{self.pending=Some(Query::Battery);Ok(Action::MockRead(Query::Battery))}
   Query::Battery=>{
    self.last_battery=now;
    if self.plan.unwrap().stage==Stage::OneShot{return Ok(self.close(Fault::Duration))}
    if self.monitor_start.is_none(){self.monitor_start=Some(now)}
    self.phase=Phase::Monitoring;Ok(Action::None)
   }
  }
 }
 fn close(&mut self,why:Fault)->Action{self.reason=Some(why);self.phase=Phase::Closing;self.pending=None;if self.opened{Action::MockClose}else{Action::RequestStop}}
 pub fn stop(&mut self,c:Context,now:u64)->Result<Action,Fault>{
  self.context(c)?;self.time(now)?;
  if matches!(self.phase,Phase::Opening|Phase::Reading|Phase::Monitoring){self.reason=Some(Fault::Stop);self.phase=Phase::Closing;self.pending=None;Ok(Action::RequestStop)}else{Ok(Action::None)}
 }
 pub fn fault(&mut self,c:Context,why:Fault,now:u64)->Result<Action,Fault>{
  self.context(c)?;self.time(now)?;
  if !matches!(why,Fault::Identity|Fault::Protocol|Fault::Storage|Fault::UncertainTransport|Fault::LinkLoss|Fault::Watchdog){return Err(Fault::WrongPhase)}
  if self.phase==Phase::Closing&&self.reason.is_some_and(|f|!matches!(f,Fault::Stop|Fault::Duration)){return Ok(Action::None)}
  if matches!(self.phase,Phase::Opening|Phase::Reading|Phase::Monitoring|Phase::Closing){Ok(self.close(why))}else{Err(Fault::WrongPhase)}
 }
 pub fn tick(&mut self,c:Context,now:u64)->Result<Action,Fault>{
  self.context(c)?;self.time(now)?;
  if !matches!(self.phase,Phase::Opening|Phase::Reading|Phase::Monitoring){return Ok(Action::None)}
  let p=self.plan.unwrap();
  if now-self.started>=p.overall_budget{self.reason=Some(Fault::Watchdog);self.phase=Phase::Closing;self.pending=None;return Ok(Action::RequestStop)}
  if self.phase!=Phase::Monitoring{return Ok(Action::None)}
  if now-self.monitor_start.unwrap()>=p.duration{return Ok(self.close(Fault::Duration))}
  if now-self.last_battery>=p.interval{self.phase=Phase::Reading;self.pending=Some(Query::Battery);return Ok(Action::MockRead(Query::Battery))}
  Ok(Action::None)
 }
 /// Caller must establish all terminal evidence; missing closure quarantines the gate.
 pub fn finish(&mut self,e:EndEvidence,now:u64)->Result<Report,Fault>{
  self.context(e.context)?;if self.phase!=Phase::Closing{return Err(Fault::WrongPhase)}self.time(now)?;
  let close_ok=if self.opened{e.close==Close::Confirmed}else{matches!(e.close,Close::NotOpened|Close::Confirmed)};
  let good=close_ok&&e.process_exited&&e.journal_verified&&e.lock_released&&!e.pending_io;
  self.phase=if good{Phase::Closed}else{Phase::Quarantined};
  Ok(self.report())
 }
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Channel{Response,Event,Other}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum CandidateError{Context,Channel,Ambiguous,Frame(FrameError),Empty}
/// Caller must establish a unique request-window association. No reassembly.
pub fn validate_candidate<'a>(expected:Context,actual:Context,channel:Channel,unique:bool,opcode:u8,raw:&'a[u8])->Result<&'a[u8],CandidateError>{
 if expected!=actual||expected.mode==Mode::Physical{return Err(CandidateError::Context)}
 if channel!=Channel::Response{return Err(CandidateError::Channel)}
 if !unique{return Err(CandidateError::Ambiguous)}
 let f=parse_response(raw,opcode,0x80).map_err(CandidateError::Frame)?;
 if f.body.is_empty(){return Err(CandidateError::Empty)}Ok(f.body)
}
#[cfg(test)]mod tests{
 use super::*;use ls16_protocol_core_v1::encode_frame;
 fn c()->Context{Context{campaign:1,generation:1,mode:Mode::Synthetic}}
 fn g()->Preconditions{Preconditions{owner_confirmed:true,exclusive_confirmed:true,target_confirmed:true,prior_session_closed:true,binary_verified:true,private_output_ready:true,no_competing_client:true,local_lock_held:true,stop_clear:true}}
 fn one()->Plan{Plan{stage:Stage::OneShot,duration:0,interval:0,overall_budget:120}}
 fn mon()->Plan{Plan{stage:Stage::Monitor,duration:120,interval:30,overall_budget:180}}
 fn prior()->PriorOneShot{PriorOneShot{context:c(),finished_at:0,identity_ok:true,journal_verified:true,close_confirmed:true,process_exited:true}}
 fn cc()->Context{Context{generation:2,..c()}}
 fn evidence(c:Context,close:Close)->EndEvidence{EndEvidence{context:c,close,process_exited:true,journal_verified:true,lock_released:true,pending_io:false}}
 fn start(p:Plan)->(Gate,Context){let mut t=Gate::default();let c=if p.stage==Stage::OneShot{c()}else{cc()};assert_eq!(t.begin(c,p,g(),Some(prior()),0),Ok(Action::MockOpen));(t,c)}
 fn init(t:&mut Gate,c:Context){assert_eq!(t.opened(c,1),Ok(Action::MockRead(Query::Model)));assert_eq!(t.reply(c,Query::Model,true,2),Ok(Action::MockRead(Query::Firmware)));assert_eq!(t.reply(c,Query::Firmware,true,3),Ok(Action::MockRead(Query::Battery)));t.reply(c,Query::Battery,true,4).unwrap();}
 #[test]fn gate_matrix_512(){for mask in 0..512u32{let b=|n:u32|mask&(1u32<<n)!=0;let p=Preconditions{owner_confirmed:b(0),exclusive_confirmed:b(1),target_confirmed:b(2),prior_session_closed:b(3),binary_verified:b(4),private_output_ready:b(5),no_competing_client:b(6),local_lock_held:b(7),stop_clear:b(8)};assert_eq!(Gate::default().begin(c(),one(),p,None,0).is_ok(),mask==511)}}
 #[test]fn physical_never_available(){for stage in [one(),mon()]{assert_eq!(Gate::default().begin(Context{mode:Mode::Physical,..cc()},stage,g(),Some(prior()),0),Err(Fault::PhysicalNotAvailable))}}
 #[test]fn one_shot_only_three(){let(mut t,c)=start(one());init(&mut t,c);assert_eq!(t.report().phase,Phase::Closing);assert_eq!(t.report().reads,3);assert_eq!(t.finish(evidence(c,Close::Confirmed),5).unwrap().phase,Phase::Closed)}
 #[test]fn stale_or_wrong_prior(){for p in [PriorOneShot{identity_ok:false,..prior()},PriorOneShot{journal_verified:false,..prior()},PriorOneShot{close_confirmed:false,..prior()},PriorOneShot{process_exited:false,..prior()},PriorOneShot{finished_at:86402,..prior()},PriorOneShot{context:Context{mode:Mode::Historical,..c()},..prior()},PriorOneShot{context:cc(),..prior()}]{assert_eq!(Gate::default().begin(cc(),mon(),g(),Some(p),86401),Err(Fault::StaleEvidence))}}
 #[test]fn age_boundary(){assert!(Gate::default().begin(cc(),mon(),g(),Some(prior()),86400).is_ok());assert_eq!(Gate::default().begin(cc(),mon(),g(),Some(prior()),86401),Err(Fault::StaleEvidence))}
 #[test]fn monitor_requires_prior(){assert_eq!(Gate::default().begin(cc(),mon(),g(),None,0),Err(Fault::StaleEvidence))}
 #[test]fn schedule_from_completion_no_burst(){let(mut t,c)=start(mon());init(&mut t,c);assert_eq!(t.tick(c,33),Ok(Action::None));assert_eq!(t.tick(c,34),Ok(Action::MockRead(Query::Battery)));assert_eq!(t.tick(c,49),Ok(Action::None));t.reply(c,Query::Battery,true,50).unwrap();assert_eq!(t.tick(c,79),Ok(Action::None));assert_eq!(t.tick(c,80),Ok(Action::MockRead(Query::Battery)));t.reply(c,Query::Battery,true,81).unwrap();assert_eq!(t.tick(c,124),Ok(Action::MockClose))}
 #[test]fn identity_failure_no_battery(){let(mut t,c)=start(one());t.opened(c,1).unwrap();t.reply(c,Query::Model,true,2).unwrap();assert_eq!(t.reply(c,Query::Firmware,false,3),Ok(Action::MockClose));assert_eq!(t.report().reason,Some(Fault::Identity));assert_eq!(t.report().reads,1)}
 #[test]fn no_concurrent_or_reused_generation(){let(mut t,c)=start(one());assert_eq!(t.begin(cc(),one(),g(),None,1),Err(Fault::Busy));init(&mut t,c);t.finish(evidence(c,Close::Confirmed),5).unwrap();assert_eq!(t.begin(c,one(),g(),None,6),Err(Fault::Context));assert!(t.begin(cc(),one(),g(),None,6).is_ok())}
 #[test]fn closure_32_combinations(){for mask in 0..32u32{let(mut t,c)=start(one());init(&mut t,c);let b=|n:u32|mask&(1u32<<n)!=0;let e=EndEvidence{context:c,close:if b(0){Close::Confirmed}else{Close::Uncertain},process_exited:b(1),journal_verified:b(2),lock_released:b(3),pending_io:!b(4)};let r=t.finish(e,5).unwrap();assert_eq!(r.may_start_new_mock,mask==31);assert!(!r.fresh_physical_data);if mask!=31{assert_eq!(t.begin(cc(),one(),g(),None,6),Err(Fault::Busy));}}}
 #[test]fn stop_before_open_requires_exit(){let(mut t,c)=start(one());assert_eq!(t.stop(c,1),Ok(Action::RequestStop));assert_eq!(t.tick(c,2),Ok(Action::None));assert_eq!(t.opened(c,2),Err(Fault::WrongPhase));assert_eq!(t.finish(evidence(c,Close::NotOpened),3).unwrap().phase,Phase::Closed)}
 #[test]fn stop_inflight_blocks_next(){let(mut t,c)=start(one());t.opened(c,1).unwrap();assert_eq!(t.stop(c,2),Ok(Action::RequestStop));assert_eq!(t.reply(c,Query::Model,true,3),Err(Fault::WrongPhase));assert_eq!(t.finish(evidence(c,Close::Confirmed),4).unwrap().phase,Phase::Closed)}
 #[test]fn stop_does_not_hide_fault(){let(mut t,c)=start(one());t.opened(c,1).unwrap();t.stop(c,2).unwrap();t.fault(c,Fault::Storage,3).unwrap();assert_eq!(t.finish(evidence(c,Close::Confirmed),4).unwrap().reason,Some(Fault::Storage))}
 #[test]fn typed_fault_no_restart(){for f in [Fault::Identity,Fault::Protocol,Fault::Storage,Fault::UncertainTransport,Fault::LinkLoss,Fault::Watchdog]{let(mut t,c)=start(mon());init(&mut t,c);assert_eq!(t.fault(c,f,5),Ok(Action::MockClose));assert_eq!(t.tick(c,90),Ok(Action::None));assert_eq!(t.report().reason,Some(f));assert_eq!(t.begin(cc(),mon(),g(),Some(prior()),90),Err(Fault::Busy));}}
 #[test]fn watchdog_no_forced_success(){let(mut t,c)=start(one());assert_eq!(t.tick(c,120),Ok(Action::RequestStop));let mut e=evidence(c,Close::NotOpened);e.process_exited=false;assert_eq!(t.finish(e,121).unwrap().phase,Phase::Quarantined)}
 #[test]fn late_open_watchdog(){let(mut t,c)=start(one());assert_eq!(t.opened(c,120),Ok(Action::MockClose));assert_eq!(t.report().reads,0);assert_eq!(t.report().reason,Some(Fault::Watchdog))}
 #[test]fn generation_and_clock(){let(mut t,c)=start(one());assert_eq!(t.opened(cc(),1),Err(Fault::Context));t.opened(c,1).unwrap();assert_eq!(t.reply(c,Query::Model,true,0),Err(Fault::Clock));assert_eq!(t.reply(c,Query::Firmware,true,2),Err(Fault::WrongPhase))}
 #[test]fn bad_plans(){for p in [Plan{overall_budget:29,..one()},Plan{duration:1,..one()},Plan{duration:59,..mon()},Plan{interval:29,..mon()},Plan{interval:121,..mon()},Plan{overall_budget:119,..mon()}]{assert_eq!(Gate::default().begin(cc(),p,g(),Some(prior()),0),Err(Fault::InvalidPlan))}}
 #[test]fn strictly_increasing_generation(){let mut t=Gate::default();let c=Context{generation:4,..c()};t.begin(c,one(),g(),None,0).unwrap();init(&mut t,c);t.finish(evidence(c,Close::Confirmed),5).unwrap();assert_eq!(t.begin(Context{generation:3,..c},one(),g(),None,6),Err(Fault::Context));assert!(t.begin(Context{generation:5,..c},one(),g(),None,6).is_ok());}
 #[test]fn prior_generation_zero_rejected(){let p=PriorOneShot{context:Context{generation:0,..c()},..prior()};assert_eq!(Gate::default().begin(cc(),mon(),g(),Some(p),0),Err(Fault::StaleEvidence));}
 #[test]fn delayed_reply_not_new_sample(){let(mut t,c)=start(mon());init(&mut t,c);assert_eq!(t.tick(c,123),Ok(Action::MockRead(Query::Battery)));assert_eq!(t.reply(c,Query::Battery,true,124),Ok(Action::MockClose));assert_eq!(t.report().reads,3);}
 #[test]fn first_fatal_preserved(){let(mut t,c)=start(one());t.opened(c,1).unwrap();t.fault(c,Fault::Storage,2).unwrap();assert_eq!(t.fault(c,Fault::LinkLoss,3),Ok(Action::None));assert_eq!(t.report().reason,Some(Fault::Storage));}
 #[test]fn channel_context_candidate(){let f=encode_frame(7,128,&[1]).unwrap();assert_eq!(validate_candidate(c(),c(),Channel::Response,true,7,&f),Ok(&[1][..]));assert_eq!(validate_candidate(c(),cc(),Channel::Response,true,7,&f),Err(CandidateError::Context));for ch in [Channel::Event,Channel::Other]{assert_eq!(validate_candidate(c(),c(),ch,true,7,&f),Err(CandidateError::Channel))}assert_eq!(validate_candidate(c(),c(),Channel::Response,false,7,&f),Err(CandidateError::Ambiguous));}
 #[test]fn empty_malformed_not_zero(){let f=encode_frame(7,128,&[]).unwrap();assert_eq!(validate_candidate(c(),c(),Channel::Response,true,7,&f),Err(CandidateError::Empty));for n in 0..f.len(){assert!(validate_candidate(c(),c(),Channel::Response,true,7,&f[..n]).is_err())}let z=encode_frame(7,128,&[0]).unwrap();assert_eq!(validate_candidate(c(),c(),Channel::Response,true,7,&z),Ok(&[0][..]));}
}
