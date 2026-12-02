//! H005c: unified synthetic state, settings, packet failures and versioned snapshots.
//! No real radio, hardware commands, medical readings or firmware execution.
use super::*;
use ls16_core_transport::decode;
use ls16_protocol_replay::hash;
pub use ls16_virtual_lab::Settings;
use serde::{Deserialize, Serialize};
use std::{fs::{File,OpenOptions},io::{Read,Write},path::Path,sync::atomic::{AtomicU64,Ordering}};
const MAX_FILE:usize=256*1024;
const SCHEMA:&str="ls16-studio-synthetic-v1";
static NEXT_INSTANCE:AtomicU64=AtomicU64::new(1);
fn next_instance()->Result<u64,StudioError>{
 NEXT_INSTANCE.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|v|v.checked_add(1)).map_err(|_|StudioError::Invalid)
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Session{instance:u64,id:u64}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum TransactionFault{TimeoutBeforeCommit,TimeoutAfterCommit,DisconnectBeforeCommit,DisconnectAfterCommit,Malformed}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum PacketFault{Timeout,Disconnect,Truncated,BadFooter,WrongOpcode}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum StudioError{Device(Error),Offline,Unauthorized,Invalid,Pending,UnknownOutcome,Malformed,Timeout,Connected,NoUndo,Integrity,Io(String)}
impl From<Error> for StudioError{fn from(e:Error)->Self{Self::Device(e)}}
fn io(e:std::io::Error)->StudioError{StudioError::Io(e.to_string())}
pub struct Studio{
 device:Device,instance:u64,settings:Settings,undo:Option<Settings>,pending:bool,
 max_display_ua:u32,wake_deadline:Option<u64>,
}
impl Default for Studio{fn default()->Self{Self::new(PowerModel::default(),68).expect("valid synthetic defaults")}}
impl Studio{
 pub fn new(power:PowerModel,battery:u8)->Result<Self,StudioError>{
  let mut s=Self{device:Device::new(power,battery)?,instance:next_instance()?,settings:Settings::default(),undo:None,pending:false,max_display_ua:power.display_ua,wake_deadline:None};
  s.sync_brightness();Ok(s)
 }
 fn sync_brightness(&mut self){self.device.model.display_ua=(u64::from(self.max_display_ua)*u64::from(self.settings.brightness)/100) as u32;}
 pub fn device(&self)->&Device{&self.device}
 pub fn display(&self)->Display{self.device.twin.display()}
 pub fn settings(&self)->Result<Settings,StudioError>{if self.pending{Err(StudioError::Pending)}else{Ok(self.settings)}}
 pub fn pending(&self)->bool{self.pending}
 pub fn connect(&mut self)->Result<Session,StudioError>{Ok(Session{instance:self.instance,id:self.device.connect()?})}
 pub fn disconnect(&mut self){self.device.disconnect();}
 fn validate_session(&self,s:Session)->Result<(),StudioError>{
  if s.instance!=self.instance||self.device.session()!=Some(s.id){return Err(StudioError::Unauthorized)}Ok(())
 }
 fn authorize(&self,s:Session)->Result<(),StudioError>{
  self.validate_session(s)?;if self.device.profile()!=Profile::FullAccess{return Err(StudioError::Unauthorized)}Ok(())
 }
 pub fn profile(&mut self,p:Profile)->Result<(),StudioError>{self.device.set_profile(p)?;Ok(())}
 pub fn full_access(&mut self,s:Session,confirmed:bool,seconds:u64)->Result<(),StudioError>{
  self.validate_session(s)?;if !confirmed{return Err(StudioError::Unauthorized)}
  self.device.full_access(s.id,confirmed,seconds)?;Ok(())
 }
 pub fn display_available(&mut self,available:bool){
  self.wake_deadline=None;self.device.display(if available{Display::Off}else{Display::Unavailable});
 }
 pub fn press(&mut self,b:Button)->Result<(),StudioError>{
  if self.display()!=Display::Unavailable&&self.settings.brightness>0{
   let deadline=self.device.now().checked_add(u64::from(self.settings.display_secs)).ok_or(StudioError::Invalid)?;
   self.device.button(b)?;self.device.display(Display::On);self.wake_deadline=Some(deadline);
  }else{self.device.button(b)?;}Ok(())
 }
 pub fn set_charge(&mut self,p:u8)->Result<(),StudioError>{
  self.device.set_charge_percent(p)?;self.power_down_display();Ok(())
 }
 fn power_down_display(&mut self){
  if self.device.battery()==0&&self.display()==Display::On{self.device.display(Display::Off);self.wake_deadline=None;}
 }
 pub fn advance(&mut self,seconds:u64)->Result<(),StudioError>{
  if seconds>MAX_ADVANCE{return Err(StudioError::Invalid)}
  let end=self.device.now().checked_add(seconds).ok_or(StudioError::Invalid)?;
  if let Some(deadline)=self.wake_deadline{
   if deadline<=end{
    self.device.advance(deadline.saturating_sub(self.device.now()))?;
    self.device.display(Display::Off);self.wake_deadline=None;
   }
  }
  self.device.advance(end-self.device.now())?;self.power_down_display();Ok(())
 }
 pub fn enable_sensor(&mut self,on:bool){self.device.sensor_enabled(on)}
 pub fn sample(&mut self,v:Sensor)->Result<(),StudioError>{self.device.inject_sample(v)?;Ok(())}
 pub fn notify(&mut self,text:&str)->Result<(),StudioError>{self.device.notify(text)?;Ok(())}
 pub fn alarm(&mut self,delay:u64)->Result<u64,StudioError>{Ok(self.device.alarm(delay)?)}
 pub fn cancel_alarm(&mut self,id:u64)->bool{self.device.cancel_alarm(id)}
 fn commit(&mut self,new:Settings)->Result<(),StudioError>{
  let deadline=if self.display()==Display::On&&new.brightness>0{Some(self.device.now().checked_add(u64::from(new.display_secs)).ok_or(StudioError::Invalid)?)}else{None};
  self.undo=Some(self.settings);self.settings=new;self.sync_brightness();self.wake_deadline=deadline;
  if self.display()==Display::On&&deadline.is_none(){self.device.display(Display::Off);}Ok(())
 }
 pub fn apply(&mut self,s:Session,new:Settings,fault:Option<TransactionFault>)->Result<Settings,StudioError>{
  self.authorize(s)?;if self.pending{return Err(StudioError::Pending)}
  if !valid_settings(new){return Err(StudioError::Invalid)}
  match fault{
   Some(TransactionFault::Malformed)=>return Err(StudioError::Malformed),
   Some(TransactionFault::TimeoutBeforeCommit)=>{self.pending=true;return Err(StudioError::UnknownOutcome)},
   Some(TransactionFault::DisconnectBeforeCommit)=>{self.pending=true;self.disconnect();return Err(StudioError::UnknownOutcome)},
   _=>{}
  }
  self.commit(new)?;
  match fault{
   Some(TransactionFault::TimeoutAfterCommit)=>{self.pending=true;Err(StudioError::UnknownOutcome)},
   Some(TransactionFault::DisconnectAfterCommit)=>{self.pending=true;self.disconnect();Err(StudioError::UnknownOutcome)},
   _=>Ok(self.settings)
  }
 }
 pub fn reconcile(&mut self,s:Session)->Result<Settings,StudioError>{self.validate_session(s)?;self.pending=false;Ok(self.settings)}
 pub fn undo(&mut self,s:Session)->Result<Settings,StudioError>{
  self.authorize(s)?;if self.pending{return Err(StudioError::Pending)}
  let prior=self.undo.ok_or(StudioError::NoUndo)?;self.commit(prior)?;self.undo=None;Ok(self.settings)
 }
 /// Inject malformed bytes before invoking the actual core decoder.
 pub fn read(&mut self,q:Query,fault:Option<PacketFault>)->Result<Reading,StudioError>{
  let mut r=self.device.read(q).map_err(|_|StudioError::Offline)?;
  match fault{
   Some(PacketFault::Timeout)=>return Err(StudioError::Timeout),
   Some(PacketFault::Disconnect)=>{self.disconnect();return Err(StudioError::Offline)},
   Some(PacketFault::Truncated)=>{r.raw.pop();},
   Some(PacketFault::BadFooter)=>{if let Some(x)=r.raw.last_mut(){*x=0;}},
   Some(PacketFault::WrongOpcode)=>r.raw[1]^=0x01,
   None=>{}
  }
  r.value=decode(q,&r.raw).map_err(|_|StudioError::Malformed)?;Ok(r)
 }
 fn require_offline(&self)->Result<(),StudioError>{
  if self.pending{return Err(StudioError::Pending)}
  if self.device.session().is_some(){return Err(StudioError::Connected)}Ok(())
 }
 pub fn snapshot_bytes(&self)->Result<Vec<u8>,StudioError>{
  self.require_offline()?;
  let payload=Wire::from_studio(self)?;
  let digest=hash(&serde_json::to_vec(&payload).map_err(|_|StudioError::Integrity)?);
  let data=serde_json::to_vec_pretty(&Envelope{schema:SCHEMA.into(),digest,payload}).map_err(|_|StudioError::Integrity)?;
  if data.len()>MAX_FILE{return Err(StudioError::Invalid)}Ok(data)
 }
 pub fn from_snapshot_bytes(bytes:&[u8])->Result<Self,StudioError>{
  if bytes.len()>MAX_FILE{return Err(StudioError::Invalid)}
  let e:Envelope=serde_json::from_slice(bytes).map_err(|_|StudioError::Integrity)?;
  if e.schema!=SCHEMA||e.digest!=hash(&serde_json::to_vec(&e.payload).map_err(|_|StudioError::Integrity)?){return Err(StudioError::Integrity)}
  e.payload.into_studio()
 }
 /// A snapshot is a new virtual branch at the saved clock, not a physical backup.
 pub fn restore_bytes(&mut self,bytes:&[u8])->Result<(),StudioError>{
  self.require_offline()?;let candidate=Self::from_snapshot_bytes(bytes)?;*self=candidate;Ok(())
 }
 /// No silent overwrite; incomplete writes fail integrity verification.
 pub fn save_new(&self,path:&Path)->Result<(),StudioError>{
  let bytes=self.snapshot_bytes()?;
  let mut f=OpenOptions::new().write(true).create_new(true).open(path).map_err(io)?;
  let result=f.write_all(&bytes).and_then(|_|f.sync_all());drop(f);
  if let Err(e)=result{let _=std::fs::remove_file(path);return Err(io(e))}Ok(())
 }
 pub fn load(path:&Path)->Result<Self,StudioError>{
  let f=File::open(path).map_err(io)?;let mut bytes=Vec::new();
  f.take((MAX_FILE+1) as u64).read_to_end(&mut bytes).map_err(io)?;
  Self::from_snapshot_bytes(&bytes)
 }
}
fn valid_settings(s:Settings)->bool{s.brightness<=100&&(1..=60).contains(&s.display_secs)}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope{schema:String,digest:String,payload:Wire}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire{
 now:u64,charge_uas:u64,power:[u32;9],profile:u8,display:u8,display_remaining:Option<u64>,sensor_on:bool,
 brightness:u8,display_secs:u8,metric:bool,hour24:bool,
 samples:Vec<(u64,u8,u32)>,notifications:Vec<(u64,String)>,alarms:Vec<(u64,u64)>,
 next_alarm:u64,dropped_samples:u64,dropped_notifications:u64,
}
impl Wire{
 fn from_studio(s:&Studio)->Result<Self,StudioError>{
  let d=&s.device;let m=d.model;let now=d.now();
  let profile=match d.profile(){Profile::Economy=>0,Profile::Normal=>1,Profile::Monitoring=>2,Profile::FullAccess=>return Err(StudioError::Connected)};
  let display=match s.display(){Display::Unavailable=>0,Display::Off=>1,Display::On=>2};
  let display_remaining=s.wake_deadline.map(|t|t.saturating_sub(now));
  let samples=d.samples.iter().map(|x|{let(k,v)=match x.value{Sensor::HeartRate(v)=>(0,u32::from(v)),Sensor::SpO2(v)=>(1,u32::from(v)),Sensor::Steps(v)=>(2,v)};(x.at,k,v)}).collect();
  Ok(Self{now,charge_uas:d.charge,power:[m.capacity_uah,m.base_ua,m.idle_radio_ua,m.economy_ua,m.normal_ua,m.monitoring_ua,m.full_access_ua,s.max_display_ua,m.sensor_ua],profile,display,display_remaining,sensor_on:d.sensor_on,
   brightness:s.settings.brightness,display_secs:s.settings.display_secs,metric:s.settings.metric,hour24:s.settings.hour24,samples,
   notifications:d.notifications.iter().map(|n|(n.at,n.text.clone())).collect(),
   alarms:d.alarms.iter().map(|(&id,&due)|(id,due)).collect(),next_alarm:d.next_alarm,dropped_samples:d.dropped_samples,dropped_notifications:d.dropped_notifications})
 }
 fn into_studio(self)->Result<Studio,StudioError>{
  let [capacity_uah,base_ua,idle_radio_ua,economy_ua,normal_ua,monitoring_ua,full_access_ua,display_ua,sensor_ua]=self.power;
  let model=PowerModel{capacity_uah,base_ua,idle_radio_ua,economy_ua,normal_ua,monitoring_ua,full_access_ua,display_ua,sensor_ua};
  let settings=Settings{brightness:self.brightness,display_secs:self.display_secs,metric:self.metric,hour24:self.hour24};
  if !model.valid()||!valid_settings(settings)||self.charge_uas>model.full_charge()||self.samples.len()>MAX_HISTORY||self.notifications.len()>MAX_NOTIFICATIONS||self.alarms.len()>MAX_ALARMS||self.next_alarm==0{return Err(StudioError::Invalid)}
  let profile=match self.profile{0=>Profile::Economy,1=>Profile::Normal,2=>Profile::Monitoring,_=>return Err(StudioError::Invalid)};
  let display=match self.display{0=>Display::Unavailable,1=>Display::Off,2=>Display::On,_=>return Err(StudioError::Invalid)};
  let wake_deadline=match (display,self.display_remaining){
   (Display::On,Some(n)) if n>0&&n<=u64::from(settings.display_secs)&&settings.brightness>0&&self.charge_uas>0=>Some(self.now.checked_add(n).ok_or(StudioError::Invalid)?),
   (Display::Unavailable|Display::Off,None)=>None,_=>return Err(StudioError::Invalid)
  };
  let mut samples=VecDeque::new();let mut last=0;
  for (at,k,v) in self.samples{
   if at<last||at>self.now{return Err(StudioError::Invalid)}last=at;
   let value=match k{0=>Sensor::HeartRate(u8::try_from(v).map_err(|_|StudioError::Invalid)?),1=>Sensor::SpO2(u8::try_from(v).map_err(|_|StudioError::Invalid)?),2=>Sensor::Steps(v),_=>return Err(StudioError::Invalid)};
   if !value.valid(){return Err(StudioError::Invalid)}samples.push_back(Sample{at,value});
  }
  let mut notifications=VecDeque::new();last=0;
  for(at,text)in self.notifications{
   if at<last||at>self.now||text.is_empty()||text.len()>160{return Err(StudioError::Invalid)}last=at;notifications.push_back(Notification{at,text});
  }
  let mut alarms=BTreeMap::new();
  for(id,due)in self.alarms{
   if id==0||id>=self.next_alarm||due<=self.now||due-self.now>604800||alarms.insert(id,due).is_some(){return Err(StudioError::Invalid)}
  }
  let mut s=Studio::new(model,100)?;
  s.device.set_profile(profile)?;s.device.twin.advance(self.now).map_err(|_|StudioError::Invalid)?;
  s.device.charge=self.charge_uas;s.device.sync_battery()?;s.device.display(display);
  s.settings=settings;s.sync_brightness();s.wake_deadline=wake_deadline;s.device.sensor_on=self.sensor_on;
  s.device.samples=samples;s.device.notifications=notifications;s.device.alarms=alarms;s.device.next_alarm=self.next_alarm;
  s.device.dropped_samples=self.dropped_samples;s.device.dropped_notifications=self.dropped_notifications;
  s.device.events.clear();s.device.dropped_events=0;s.device.emit(Event::SnapshotRestored);
  Ok(s)
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 use ls16_core_transport::Datum;
 fn ready()->(Studio,Session){let mut s=Studio::default();let id=s.connect().unwrap();s.full_access(id,true,60).unwrap();(s,id)}
 fn changed()->Settings{Settings{brightness:20,display_secs:10,metric:false,hour24:false}}
 #[test]fn full_access_required(){let mut s=Studio::default();let id=s.connect().unwrap();assert_eq!(s.apply(id,changed(),None),Err(StudioError::Unauthorized));}
 #[test]fn expiry_blocks_settings(){let(mut s,id)=ready();s.advance(60).unwrap();assert_eq!(s.apply(id,changed(),None),Err(StudioError::Unauthorized));}
 #[test]fn update_affects_display_and_power(){let(mut s,id)=ready();s.display_available(true);s.apply(id,changed(),None).unwrap();let off=s.device.current_ua();s.press(Button::Crown).unwrap();assert_eq!(s.device.current_ua()-off,1000);s.advance(9).unwrap();assert_eq!(s.display(),Display::On);s.advance(1).unwrap();assert_eq!(s.display(),Display::Off);}
 #[test]fn headless_stays_unavailable(){let(mut s,id)=ready();s.apply(id,changed(),None).unwrap();s.press(Button::Crown).unwrap();assert_eq!(s.display(),Display::Unavailable);}
 #[test]fn zero_brightness_does_not_wake(){let(mut s,id)=ready();s.display_available(true);s.apply(id,Settings{brightness:0,..changed()},None).unwrap();s.press(Button::Crown).unwrap();assert_eq!(s.display(),Display::Off);}
 #[test]fn timeout_before_commit(){let(mut s,id)=ready();assert_eq!(s.apply(id,changed(),Some(TransactionFault::TimeoutBeforeCommit)),Err(StudioError::UnknownOutcome));assert_eq!(s.apply(id,changed(),None),Err(StudioError::Pending));assert_eq!(s.reconcile(id),Ok(Settings::default()));}
 #[test]fn timeout_after_commit(){let(mut s,id)=ready();assert_eq!(s.apply(id,changed(),Some(TransactionFault::TimeoutAfterCommit)),Err(StudioError::UnknownOutcome));assert_eq!(s.settings(),Err(StudioError::Pending));assert_eq!(s.reconcile(id),Ok(changed()));assert_eq!(s.undo(id),Ok(Settings::default()));assert_eq!(s.undo(id),Err(StudioError::NoUndo));}
 #[test]fn disconnect_after_commit(){let(mut s,id)=ready();assert_eq!(s.apply(id,changed(),Some(TransactionFault::DisconnectAfterCommit)),Err(StudioError::UnknownOutcome));assert_eq!(s.reconcile(id),Err(StudioError::Unauthorized));assert!(matches!(s.snapshot_bytes(),Err(StudioError::Pending)));let new=s.connect().unwrap();assert_eq!(s.reconcile(new),Ok(changed()));assert_eq!(s.undo(new),Err(StudioError::Unauthorized));}
 #[test]fn disconnect_before_commit(){let(mut s,id)=ready();assert_eq!(s.apply(id,changed(),Some(TransactionFault::DisconnectBeforeCommit)),Err(StudioError::UnknownOutcome));let new=s.connect().unwrap();assert_eq!(s.reconcile(new),Ok(Settings::default()));}
 #[test]fn malformed_rejected_without_change(){let(mut s,id)=ready();assert_eq!(s.apply(id,changed(),Some(TransactionFault::Malformed)),Err(StudioError::Malformed));assert_eq!(s.settings(),Ok(Settings::default()));}
 #[test]fn wrong_instance_denied(){let(_,old)=ready();let(mut s,_)=ready();assert_eq!(s.apply(old,changed(),None),Err(StudioError::Unauthorized));}
 #[test]fn malformed_packets_reach_decoder(){let(mut s,_)=ready();for f in [PacketFault::Truncated,PacketFault::BadFooter,PacketFault::WrongOpcode]{assert_eq!(s.read(Query::Battery,Some(f)),Err(StudioError::Malformed));}assert!(matches!(s.read(Query::Battery,None).unwrap().value,Datum::Percent(68)));}
 #[test]fn packet_timeout_and_disconnect(){let(mut s,_)=ready();assert_eq!(s.read(Query::Model,Some(PacketFault::Timeout)),Err(StudioError::Timeout));assert!(s.read(Query::Model,None).is_ok());assert_eq!(s.read(Query::Model,Some(PacketFault::Disconnect)),Err(StudioError::Offline));assert_eq!(s.read(Query::Model,None),Err(StudioError::Offline));}
 #[test]fn connected_snapshot_denied(){let(s,_)=ready();assert!(matches!(s.snapshot_bytes(),Err(StudioError::Connected)));}
 #[test]fn snapshot_roundtrip(){let(mut s,id)=ready();s.apply(id,changed(),None).unwrap();s.enable_sensor(true);s.sample(Sensor::Steps(42)).unwrap();s.notify("synthetic").unwrap();s.alarm(20).unwrap();s.advance(3).unwrap();s.disconnect();let data=s.snapshot_bytes().unwrap();let mut t=Studio::from_snapshot_bytes(&data).unwrap();assert_eq!(t.settings(),Ok(changed()));assert_eq!(t.device.now(),3);assert_eq!(t.device.remaining_uas(),s.device.remaining_uas());assert_eq!(t.device.samples(),s.device.samples());assert_eq!(t.device.notifications(),s.device.notifications());assert_eq!(t.device.session(),None);assert_eq!(t.snapshot_bytes().unwrap(),data);t.advance(17).unwrap();assert!(t.device.events().iter().any(|e|e.event==Event::AlarmFired(1)));}
 #[test]fn snapshot_display_timer(){let mut s=Studio::default();s.display_available(true);s.press(Button::Crown).unwrap();s.advance(2).unwrap();let mut t=Studio::from_snapshot_bytes(&s.snapshot_bytes().unwrap()).unwrap();assert_eq!(t.display(),Display::On);t.advance(3).unwrap();assert_eq!(t.display(),Display::Off);}
 #[test]fn restored_session_invalid(){let(mut s,old)=ready();s.disconnect();let bytes=s.snapshot_bytes().unwrap();s.restore_bytes(&bytes).unwrap();let new=s.connect().unwrap();assert_ne!(old,new);assert_eq!(s.full_access(old,true,60),Err(StudioError::Unauthorized));}
 #[test]fn corrupted_snapshot_is_atomic(){let mut s=Studio::default();let mut b=s.snapshot_bytes().unwrap();b.truncate(b.len()-5);let before=s.device.remaining_uas();assert!(s.restore_bytes(&b).is_err());assert_eq!(s.device.remaining_uas(),before);}
 #[test]fn digest_mismatch(){let s=Studio::default();let mut e:Envelope=serde_json::from_slice(&s.snapshot_bytes().unwrap()).unwrap();e.payload.brightness=33;assert!(matches!(Studio::from_snapshot_bytes(&serde_json::to_vec(&e).unwrap()),Err(StudioError::Integrity)));}
 #[test]fn valid_digest_invalid_semantics(){let s=Studio::default();let mut e:Envelope=serde_json::from_slice(&s.snapshot_bytes().unwrap()).unwrap();e.payload.profile=3;e.digest=hash(&serde_json::to_vec(&e.payload).unwrap());assert!(matches!(Studio::from_snapshot_bytes(&serde_json::to_vec(&e).unwrap()),Err(StudioError::Invalid)));}
 #[test]fn oversized_snapshot(){assert!(matches!(Studio::from_snapshot_bytes(&vec![0;MAX_FILE+1]),Err(StudioError::Invalid)));}
 #[test]fn save_new_and_reload(){let s=Studio::default();let path=std::env::temp_dir().join(format!("ls16-synthetic-{}-{}.json",std::process::id(),s.instance));s.save_new(&path).unwrap();assert!(s.save_new(&path).is_err());let t=Studio::load(&path).unwrap();assert_eq!(t.snapshot_bytes().unwrap(),s.snapshot_bytes().unwrap());std::fs::remove_file(path).unwrap();}
 #[test]fn battery_zero_turns_display_off(){let mut s=Studio::default();s.display_available(true);s.press(Button::Crown).unwrap();s.set_charge(0).unwrap();assert_eq!(s.display(),Display::Off);assert!(s.snapshot_bytes().is_ok());}
}
