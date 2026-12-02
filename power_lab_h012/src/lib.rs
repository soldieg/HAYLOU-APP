//! H012: in-process energy workload lab, not a hardware power estimator.
//! No physical control, no radio, no SET, no measured results.
#![forbid(unsafe_code)]
use ls16_virtual_peripheral_h013::{Peripheral,Session,Settings,Query,Reading,Fault as VirtualFault,Source};
use ls16_ble_readiness_ble001::Mode;
use std::collections::BTreeSet;
pub const MAX_TIME:u64=86400;
pub const MAX_LEASE:u64=600;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Profile{Normal,Economy,Headless,Monitoring,FullAccess,Development}
impl Profile{
 pub const ALL:[Self;6]=[Self::Normal,Self::Economy,Self::Headless,Self::Monitoring,Self::FullAccess,Self::Development];
 pub fn config(self)->Config{match self{
 Self::Normal=>Config{brightness:60,timeout:5,wrist:true,suppress:false},
 Self::Headless=>Config{brightness:20,timeout:5,wrist:false,suppress:true},
 _=>Config{brightness:20,timeout:5,wrist:false,suppress:false}
 }}
 pub fn host(self)->Host{match self{Self::Monitoring=>Host::Monitor,Self::FullAccess=>Host::Temporary,Self::Development=>Host::Development,_=>Host::Idle}}
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub struct Config{pub brightness:u8,pub timeout:u64,pub wrist:bool,pub suppress:bool}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Host{Idle,Monitor,Temporary,Development}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Event{Button,Wrist,Alert,SensorWorkload}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Error{Range,Clock,Denied,Busy,Disconnected,Limit,Virtual,Incompatible,InvalidInterval,Duplicate,Unbalanced}
impl From<VirtualFault> for Error{fn from(_:VirtualFault)->Self{Self::Virtual}}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]struct Lease{session:Session,expires:u64}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Default)]pub struct Exposure{
 pub elapsed_s:u64,pub display_logical_s:u64,pub brightness_percent_seconds:u64,
 pub connected_logical_s:u64,pub temporary_access_s:u64,pub queries:u32,
 pub basic_queries:u32,pub extended_queries:u32,pub button_events:u32,pub wrist_events:u32,
 pub alert_events:u32,pub sensor_workload_markers:u32,
}
pub struct Lab{
 profile:Profile,config:Config,host:Host,p:Peripheral,s:Option<Session>,
 time:u64,wake_until:u64,lease:Option<Lease>,last_poll:Option<u64>,ex:Exposure
}
impl Lab{
 pub fn new(id:u64,profile:Profile)->Result<Self,Error>{
  let mut p=Peripheral::new(id)?;let config=profile.config();
  p.set_lab_state(Settings{brightness:config.brightness,duration:config.timeout as u16,..p.settings()})?;
  Ok(Self{profile,config,host:profile.host(),p,s:None,time:0,wake_until:0,lease:None,last_poll:None,ex:Exposure::default()})
 }
 pub fn profile(&self)->Profile{self.profile}pub fn config(&self)->Config{self.config}
 pub fn now(&self)->u64{self.time}pub fn exposure(&self)->Exposure{self.ex}
 pub fn active(&self)->bool{self.lease.is_some_and(|l|Some(l.session)==self.s&&self.time<l.expires)}
 pub fn advance_to(&mut self,to:u64)->Result<(),Error>{
  if to<self.time{return Err(Error::Clock)}
  if to>MAX_TIME{return Err(Error::Limit)}
  let dt=to-self.time;
  self.p.advance(dt)?;
  let screen=if self.config.suppress{0}else{self.wake_until.min(to).saturating_sub(self.time)};
  self.ex.display_logical_s+=screen;
  self.ex.brightness_percent_seconds+=screen*u64::from(self.config.brightness);
  if self.s.is_some(){self.ex.connected_logical_s+=dt}
  if let Some(l)=self.lease{if Some(l.session)==self.s{self.ex.temporary_access_s+=l.expires.min(to).saturating_sub(self.time)}}
  self.time=to;self.ex.elapsed_s=to;
  if self.lease.is_some_and(|l|to>=l.expires){self.lease=None}
  Ok(())
 }
 pub fn event(&mut self,e:Event)->Result<(),Error>{
  let count=match e{Event::Button=>&mut self.ex.button_events,Event::Wrist=>&mut self.ex.wrist_events,Event::Alert=>&mut self.ex.alert_events,Event::SensorWorkload=>&mut self.ex.sensor_workload_markers};
  if *count>=4096{return Err(Error::Limit)}*count+=1;
  // Proposed wake model only. No claim of native event delivery or rail state.
  let period=match e{Event::Button=>self.config.timeout,Event::Wrist if self.config.wrist=>5,_=>0};
  if period>0&&!self.config.suppress{self.wake_until=self.time.checked_add(period).ok_or(Error::Limit)?}
  Ok(())
 }
 pub fn connect(&mut self)->Result<(),Error>{
  if self.s.is_some(){return Err(Error::Busy)}
  let s=self.p.open(Mode::Synthetic)?;self.s=Some(s);self.lease=None;self.last_poll=None;Ok(())
 }
 pub fn disconnect(&mut self)->Result<(),Error>{
  let s=self.s.ok_or(Error::Disconnected)?;
  self.p.close(s)?;self.s=None;self.lease=None;self.last_poll=None;Ok(())
 }
 /// Temporary host-side permission to the known extra GETs; no hardware permissions.
 pub fn grant(&mut self,ttl:u64,explicit_confirmation:bool)->Result<(),Error>{
  let s=self.s.ok_or(Error::Disconnected)?;
  if !explicit_confirmation||!matches!(self.host,Host::Temporary|Host::Development){return Err(Error::Denied)}
  if self.active(){return Err(Error::Busy)}
  if ttl==0||ttl>MAX_LEASE||self.time+ttl>MAX_TIME{return Err(Error::Range)}
  self.lease=Some(Lease{session:s,expires:self.time+ttl});Ok(())
 }
 pub fn cancel(&mut self){self.lease=None}
 pub fn read(&mut self,q:Query)->Result<Reading,Error>{
  let s=self.s.ok_or(Error::Disconnected)?;
  let basic=matches!(q,Query::Model|Query::Firmware|Query::Battery);
  if !basic&&(!self.active()||!Query::SYNTH.contains(&q)){return Err(Error::Denied)}
  let r=self.p.read(s,&q.request())?;
  if !matches!(r.source,Source::Synthetic{..}){return Err(Error::Virtual)}
  self.ex.queries=self.ex.queries.checked_add(1).ok_or(Error::Limit)?;
  if basic{self.ex.basic_queries+=1}else{self.ex.extended_queries+=1}
  Ok(r)
 }
 pub fn poll_if_due(&mut self)->Result<bool,Error>{
  if self.host!=Host::Monitor{return Err(Error::Denied)}
  if self.last_poll.is_some_and(|t|self.time-t<30){return Ok(false)}
  self.read(Query::Battery)?;self.last_poll=Some(self.time);Ok(true)
 }
}
// Pure calculations. These types carry no measured provenance; caller must validate the run
// against POWER-001 before interpreting any physical result. No conversion of SOC into energy.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Scope{SocQuantization,SocDeclared,BatteryDischarge,UsbChargeInput}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct Bounds{pub scope:Scope,pub point:f64,pub lower:f64,pub upper:f64}
impl Bounds{fn valid(self)->bool{[self.point,self.lower,self.upper].iter().all(|v|v.is_finite())&&self.lower<=self.point&&self.point<=self.upper}}
fn nonneg(v:f64)->bool{v.is_finite()&&v>=0.0}
fn duration(t:f64,u:f64)->bool{t.is_finite()&&nonneg(u)&&t>u&&(t+u).is_finite()}
fn checked(b:Bounds)->Result<Bounds,Error>{if b.valid(){Ok(b)}else{Err(Error::InvalidInterval)}}
pub fn soc(start:f64,end:f64,t:f64,ut:f64,q:f64,accuracy:Option<f64>)->Result<Bounds,Error>{
 if ![start,end].iter().all(|v|(0.0..=100.0).contains(v))||!duration(t,ut)||!(q>0.0&&q<=100.0)||accuracy.is_some_and(|a|!nonneg(a)){return Err(Error::Range)}
 let d=start-end;let e=q+2.0*accuracy.unwrap_or(0.0);if !e.is_finite(){return Err(Error::Range)}
 let l=(d-e).max(-100.0);let h=(d+e).min(100.0);
 let a=[l*3600.0/(t-ut),l*3600.0/(t+ut),h*3600.0/(t-ut),h*3600.0/(t+ut)];
 checked(Bounds{scope:if accuracy.is_some(){Scope::SocDeclared}else{Scope::SocQuantization},point:d*3600.0/t,lower:a.into_iter().fold(f64::INFINITY,f64::min),upper:a.into_iter().fold(f64::NEG_INFINITY,f64::max)})
}
pub fn energy(e:f64,ue:f64,t:f64,ut:f64,scope:Scope)->Result<Bounds,Error>{
 if !matches!(scope,Scope::BatteryDischarge|Scope::UsbChargeInput)||!nonneg(e)||!nonneg(ue)||!duration(t,ut){return Err(Error::Range)}
 checked(Bounds{scope,point:e*3600.0/t,lower:(e-ue).max(0.0)*3600.0/(t+ut),upper:(e+ue)*3600.0/(t-ut)})
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Direction{Higher,Lower,Inconclusive}
pub fn direction(l:f64,h:f64)->Direction{if l>0.0{Direction::Higher}else if h<0.0{Direction::Lower}else{Direction::Inconclusive}}
pub fn difference(a:Bounds,b:Bounds)->Result<Bounds,Error>{
 if a.scope!=b.scope{return Err(Error::Incompatible)}
 if !a.valid()||!b.valid(){return Err(Error::InvalidInterval)}
 checked(Bounds{scope:a.scope,point:b.point-a.point,lower:b.lower-a.upper,upper:b.upper-a.lower})
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Order{AB,BA}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct Pair{pub id:u64,pub order:Order,pub comparable:bool,pub a:Bounds,pub b:Bounds}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct Summary{pub n:usize,pub mean:f64,pub lower:f64,pub upper:f64,pub direction:Direction}
pub fn summarize(p:&[Pair])->Result<Summary,Error>{
 if p.len()<4||p.len()>1024{return Err(Error::Range)}
 if p.iter().filter(|p|p.order==Order::AB).count()*2!=p.len(){return Err(Error::Unbalanced)}
 let mut ids=BTreeSet::new();let mut mean=0.0;let mut lo=f64::INFINITY;let mut hi=f64::NEG_INFINITY;
 for x in p{
  if !x.comparable||x.a.scope!=p[0].a.scope{return Err(Error::Incompatible)}
  if x.id==0||!ids.insert(x.id){return Err(Error::Duplicate)}
  let d=difference(x.a,x.b)?;mean+=d.point/(p.len() as f64);lo=lo.min(d.lower);hi=hi.max(d.upper);
 }
 if !mean.is_finite(){return Err(Error::InvalidInterval)}
 Ok(Summary{n:p.len(),mean,lower:lo,upper:hi,direction:direction(lo,hi)})
}
/// Deterministic proposed workloads, not experiments. Same four manual wake markers and
/// two alert/sensor markers. Only host policy and screen logic vary.
pub fn simulate(profile:Profile)->Result<Exposure,Error>{
 let mut l=Lab::new(1,profile)?;
 if profile.host()!=Host::Idle{
  l.connect()?;
  for q in [Query::Model,Query::Firmware]{l.read(q)?;}
  if profile==Profile::Monitoring{l.poll_if_due()?;}else{l.read(Query::Battery)?;}
 }
 if profile==Profile::FullAccess||profile==Profile::Development{
  l.grant(60,true)?;
  for q in [Query::Brightness,Query::Duration,Query::Units,Query::TimeFormat,Query::BatteryState]{l.read(q)?;}
 }
 for t in [10,25,30,40,50,60,75,90,100,120]{
  l.advance_to(t)?;
  match t{10|75=>l.event(Event::Button)?,25|90=>l.event(Event::Wrist)?,40|100=>l.event(Event::Alert)?,50|60=>l.event(Event::SensorWorkload)?,_=>{}}
  if profile==Profile::Monitoring&&t<120{l.poll_if_due()?;}
  if t==30&&profile==Profile::FullAccess{l.cancel()}
  if t==50&&profile==Profile::Development{l.read(Query::Brightness)?;}
 }
 if l.s.is_some(){l.disconnect()?}
 Ok(l.exposure())
}
#[cfg(test)]mod tests{
 use super::*;
 fn lab(p:Profile)->Lab{Lab::new(1,p).unwrap()}
 #[test]fn profiles(){for p in Profile::ALL{assert_eq!(lab(p).profile(),p)}assert_eq!(Profile::Normal.config(),Config{brightness:60,timeout:5,wrist:true,suppress:false});assert_eq!(Profile::Economy.config(),Config{brightness:20,timeout:5,wrist:false,suppress:false});}
 #[test]fn workloads(){let n=simulate(Profile::Normal).unwrap();let e=simulate(Profile::Economy).unwrap();let h=simulate(Profile::Headless).unwrap();assert_eq!((n.display_logical_s,n.brightness_percent_seconds),(20,1200));assert_eq!((e.display_logical_s,e.brightness_percent_seconds),(10,200));assert_eq!((h.display_logical_s,h.brightness_percent_seconds),(0,0));for p in Profile::ALL{let x=simulate(p).unwrap();assert_eq!((x.elapsed_s,x.button_events,x.wrist_events,x.alert_events,x.sensor_workload_markers),(120,2,2,2,2));}}
 #[test]fn overlapping_wakes(){let mut l=lab(Profile::Normal);l.event(Event::Button).unwrap();l.advance_to(3).unwrap();l.event(Event::Wrist).unwrap();l.advance_to(20).unwrap();assert_eq!(l.exposure().display_logical_s,8);}
 #[test]fn split_clock_invariant(){let mut a=lab(Profile::Normal);let mut b=lab(Profile::Normal);for l in [&mut a,&mut b]{l.connect().unwrap();l.event(Event::Button).unwrap();}a.advance_to(20).unwrap();for t in 1..=20{b.advance_to(t).unwrap();}assert_eq!(a.exposure(),b.exposure());}
 #[test]fn invalid_clock_no_mutation(){let mut l=lab(Profile::Normal);l.advance_to(5).unwrap();let e=l.exposure();assert_eq!(l.advance_to(4),Err(Error::Clock));assert_eq!(l.advance_to(MAX_TIME+1),Err(Error::Limit));assert_eq!(l.exposure(),e);}
 #[test]fn grant_requires_connection(){let mut l=lab(Profile::FullAccess);assert_eq!(l.grant(10,true),Err(Error::Disconnected));l.connect().unwrap();assert_eq!(l.grant(10,false),Err(Error::Denied));assert_eq!(l.grant(0,true),Err(Error::Range));assert_eq!(l.grant(MAX_LEASE+1,true),Err(Error::Range));}
 #[test]fn ordinary_modes_deny(){for p in [Profile::Normal,Profile::Economy,Profile::Headless,Profile::Monitoring]{let mut l=lab(p);l.connect().unwrap();assert_eq!(l.grant(10,true),Err(Error::Denied));assert_eq!(l.read(Query::Brightness),Err(Error::Denied));}}
 #[test]fn expiry_exact_and_no_renew(){let mut l=lab(Profile::FullAccess);l.connect().unwrap();l.grant(10,true).unwrap();assert_eq!(l.grant(20,true),Err(Error::Busy));l.advance_to(9).unwrap();assert!(l.active());assert!(l.read(Query::Brightness).is_ok());l.advance_to(10).unwrap();assert!(!l.active());assert_eq!(l.read(Query::Brightness),Err(Error::Denied));assert_eq!(l.exposure().temporary_access_s,10);}
 #[test]fn cancel_and_reconnect(){let mut l=lab(Profile::Development);l.connect().unwrap();l.grant(60,true).unwrap();l.advance_to(4).unwrap();l.cancel();assert!(!l.active());l.advance_to(5).unwrap();l.grant(10,true).unwrap();l.advance_to(7).unwrap();l.disconnect().unwrap();l.connect().unwrap();assert!(!l.active());assert_eq!(l.read(Query::Units),Err(Error::Denied));assert_eq!(l.exposure().temporary_access_s,6);}
 #[test]fn lease_no_physical_or_config_mutation(){let mut l=lab(Profile::FullAccess);l.connect().unwrap();let c=l.config();l.grant(10,true).unwrap();for q in Query::SYNTH{assert!(l.read(q).is_ok());}for q in [Query::LanguagesOpaque,Query::MusicStorage,Query::ProtocolVersion]{assert_eq!(l.read(q),Err(Error::Denied));}l.cancel();assert_eq!(l.config(),c);}
 #[test]fn monitor_no_burst(){let mut l=lab(Profile::Monitoring);l.connect().unwrap();assert!(l.poll_if_due().unwrap());l.advance_to(29).unwrap();assert!(!l.poll_if_due().unwrap());l.advance_to(100).unwrap();assert!(l.poll_if_due().unwrap());assert!(!l.poll_if_due().unwrap());assert_eq!(l.exposure().queries,2);}
 #[test]fn host_cost_not_device_policy(){let a=simulate(Profile::Economy).unwrap();for p in [Profile::Monitoring,Profile::FullAccess,Profile::Development]{let x=simulate(p).unwrap();assert_eq!(x.display_logical_s,a.display_logical_s);assert_eq!(x.connected_logical_s,120);assert!(x.queries>0)}}
 #[test]fn full_access_scenarios(){assert_eq!(simulate(Profile::FullAccess).unwrap().temporary_access_s,30);assert_eq!(simulate(Profile::Development).unwrap().temporary_access_s,60);}
 #[test]fn soc_math(){let b=soc(80.,72.,28800.,0.,1.,None).unwrap();assert_eq!((b.point,b.lower,b.upper),(1.,0.875,1.125));let c=soc(70.,71.,3600.,0.,1.,None).unwrap();assert_eq!((c.point,c.lower,c.upper),(-1.,-2.,0.));}
 #[test]fn energy_math(){let a=energy(20.,2.,7200.,0.,Scope::BatteryDischarge).unwrap();assert_eq!((a.point,a.lower,a.upper),(10.,9.,11.));assert_eq!(energy(1.,2.,3600.,0.,Scope::UsbChargeInput).unwrap().lower,0.);}
 #[test]fn invalid_math(){for v in [f64::NAN,f64::INFINITY,-1.]{assert!(soc(v,0.,3600.,0.,1.,None).is_err());assert!(energy(v,1.,3600.,0.,Scope::BatteryDischarge).is_err());}assert!(soc(70.,60.,0.,0.,1.,None).is_err());assert!(energy(1.,1.,1.,1.,Scope::BatteryDischarge).is_err());assert!(soc(70.,60.,10.,0.,0.,None).is_err());}
 #[test]fn boundaries_not_mixed(){let a=energy(10.,1.,3600.,0.,Scope::BatteryDischarge).unwrap();let b=energy(10.,1.,3600.,0.,Scope::UsbChargeInput).unwrap();assert_eq!(difference(a,b),Err(Error::Incompatible));assert_eq!(difference(soc(80.,70.,3600.,0.,1.,None).unwrap(),soc(80.,70.,3600.,0.,1.,Some(1.)).unwrap()),Err(Error::Incompatible));}
 #[test]fn pair_gates(){let a=energy(20.,1.,7200.,0.,Scope::BatteryDischarge).unwrap();let b=energy(30.,1.,7200.,0.,Scope::BatteryDischarge).unwrap();let mut p=[Pair{id:1,order:Order::AB,comparable:true,a,b},Pair{id:2,order:Order::BA,comparable:true,a,b},Pair{id:3,order:Order::BA,comparable:true,a,b},Pair{id:4,order:Order::AB,comparable:true,a,b}];let s=summarize(&p).unwrap();assert_eq!((s.n,s.mean,s.lower,s.upper,s.direction),(4,5.,4.,6.,Direction::Higher));assert!(summarize(&p[..3]).is_err());p[3].b=a;assert_eq!(summarize(&p).unwrap().direction,Direction::Inconclusive);p[3].id=1;assert_eq!(summarize(&p),Err(Error::Duplicate));p[3].id=4;p[3].comparable=false;assert_eq!(summarize(&p),Err(Error::Incompatible));}
}
