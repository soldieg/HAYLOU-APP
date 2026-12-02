//! H005b: isolated, deterministic synthetic peripherals and power accounting.
//! No Bluetooth stack, firmware execution, medical measurements or calibration.
use ls16_digital_twin::{Button,Display,Profile,Twin};
use ls16_core_transport::{Query,Reading,ReadTransport,VirtualTransport};
use std::collections::{BTreeMap,VecDeque};

pub const MAX_HISTORY:usize=256;
pub const MAX_NOTIFICATIONS:usize=32;
pub const MAX_ALARMS:usize=16;
pub const MAX_EVENTS:usize=512;
pub const MAX_ADVANCE:u64=86400;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct PowerModel {
 pub capacity_uah:u32,pub base_ua:u32,pub idle_radio_ua:u32,
 pub economy_ua:u32,pub normal_ua:u32,pub monitoring_ua:u32,
 pub full_access_ua:u32,pub display_ua:u32,pub sensor_ua:u32,
}
impl Default for PowerModel {
 fn default()->Self{Self{capacity_uah:280000,base_ua:400,idle_radio_ua:100,economy_ua:200,normal_ua:450,monitoring_ua:700,full_access_ua:1800,display_ua:5000,sensor_ua:1500}}
}
impl PowerModel {
 fn valid(self)->bool{self.capacity_uah>0&&self.capacity_uah<=10000000}
 fn full_charge(self)->u64{u64::from(self.capacity_uah)*3600}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Sensor {HeartRate(u8),SpO2(u8),Steps(u32)}
impl Sensor {fn valid(self)->bool{match self{Self::HeartRate(v)=>v>0,Self::SpO2(v)=>v<=100,Self::Steps(_)=>true}}}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Sample {pub at:u64,pub value:Sensor}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Notification {pub at:u64,pub text:String}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum Event {Connected,Disconnected,Button(Button),AlarmFired(u64),AlarmMissed(u64),Notification,Haptic,PowerOff,PowerRestored,SnapshotRestored,AccessEnded,WristRaised,WristWake}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct TimedEvent {pub at:u64,pub event:Event}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Error {Invalid,Offline,Unauthorized,Capacity,SensorDisabled,Connected,Overflow,Core}
#[derive(Clone)]
pub struct Snapshot {
 taken_at:u64, model:PowerModel, charge:u64, display:Display, sensor_on:bool,ambient_ua:u32,
 samples:VecDeque<Sample>, notifications:VecDeque<Notification>,
 alarms:BTreeMap<u64,u64>, next_alarm:u64, dropped_samples:u64,dropped_notifications:u64,
}
pub struct Device {
 twin:Twin,model:PowerModel,charge:u64,sensor_on:bool,ambient_ua:u32,
 samples:VecDeque<Sample>,notifications:VecDeque<Notification>,
 alarms:BTreeMap<u64,u64>,next_alarm:u64,events:VecDeque<TimedEvent>,
 dropped_samples:u64,dropped_notifications:u64,dropped_events:u64,
}
fn push_bounded<T>(q:&mut VecDeque<T>,x:T,cap:usize,dropped:&mut u64){
 if q.len()==cap{q.pop_front();*dropped=dropped.saturating_add(1);}
 q.push_back(x);
}
impl Default for Device {fn default()->Self{Self::new(PowerModel::default(),68).expect("valid synthetic defaults")}}
impl Device {
 pub fn new(model:PowerModel,percent:u8)->Result<Self,Error>{
  if !model.valid()||percent>100{return Err(Error::Invalid)}
  let mut twin=Twin::default();twin.inject_battery(percent).map_err(|_|Error::Core)?;twin.drain_events();
  Ok(Self{twin,model,charge:model.full_charge()*u64::from(percent)/100,sensor_on:false,ambient_ua:0,samples:VecDeque::new(),notifications:VecDeque::new(),alarms:BTreeMap::new(),next_alarm:1,events:VecDeque::new(),dropped_samples:0,dropped_notifications:0,dropped_events:0})
 }
 pub fn now(&self)->u64{self.twin.now()}
 pub fn battery(&self)->u8{self.twin.battery()}
 pub fn remaining_uas(&self)->u64{self.charge}
 pub fn profile(&self)->Profile{self.twin.profile()}
 pub fn samples(&self)->&VecDeque<Sample>{&self.samples}
 pub fn notifications(&self)->&VecDeque<Notification>{&self.notifications}
 pub fn events(&self)->&VecDeque<TimedEvent>{&self.events}
 pub fn losses(&self)->(u64,u64,u64){(self.dropped_samples,self.dropped_notifications,self.dropped_events)}
 pub fn alarm_count(&self)->usize{self.alarms.len()}
 pub fn session(&self)->Option<u64>{self.twin.session()}
 fn emit(&mut self,event:Event){let at=self.now();push_bounded(&mut self.events,TimedEvent{at,event},MAX_EVENTS,&mut self.dropped_events);}
 fn discard_twin_events(&mut self){self.twin.drain_events();}
 fn sync_battery(&mut self)->Result<(),Error>{
  let before=self.battery();
  let p=(self.charge*100).div_ceil(self.model.full_charge()) as u8;
  if p!=before{
   let connected=self.session().is_some();let access=self.profile()==Profile::FullAccess;
   self.twin.inject_battery(p).map_err(|_|Error::Core)?;self.discard_twin_events();
   if before!=0&&p==0{
    if access{self.emit(Event::AccessEnded);}
    if connected{self.emit(Event::Disconnected);}
    self.emit(Event::PowerOff);
   }else if before==0&&p>0{self.emit(Event::PowerRestored);}
  }
  Ok(())
 }
 pub fn set_charge_percent(&mut self,p:u8)->Result<(),Error>{
  if p>100{return Err(Error::Invalid)}
  self.charge=self.model.full_charge()*u64::from(p)/100;self.sync_battery()
 }
 pub fn connect(&mut self)->Result<u64,Error>{
  let was=self.session().is_some();let s=self.twin.connect().map_err(|_|Error::Offline)?;self.discard_twin_events();
  if !was{self.emit(Event::Connected);}Ok(s)
 }
 pub fn disconnect(&mut self){
  let was=self.session().is_some();let access=self.profile()==Profile::FullAccess;
  self.twin.disconnect();self.discard_twin_events();
  if access{self.emit(Event::AccessEnded);}if was{self.emit(Event::Disconnected);}
 }
 pub fn set_profile(&mut self,p:Profile)->Result<(),Error>{
  let access=self.profile()==Profile::FullAccess;
  self.twin.set_profile(p).map_err(|_|Error::Invalid)?;self.discard_twin_events();
  if access{self.emit(Event::AccessEnded);}Ok(())
 }
 pub fn full_access(&mut self,id:u64,authorized:bool,secs:u64)->Result<(),Error>{
  self.twin.enter_full_access(id,authorized,secs).map_err(|_|Error::Unauthorized)?;self.discard_twin_events();Ok(())
 }
 pub fn display(&mut self,state:Display){self.twin.inject_display(state);self.discard_twin_events();}
 pub fn sensor_enabled(&mut self,on:bool){self.sensor_on=on;}
 pub fn current_ua(&self)->u64{
  if self.charge==0{return 0;}
  let radio=if self.session().is_none(){self.model.idle_radio_ua}else{match self.profile(){Profile::Economy=>self.model.economy_ua,Profile::Normal=>self.model.normal_ua,Profile::Monitoring=>self.model.monitoring_ua,Profile::FullAccess=>self.model.full_access_ua}};
  u64::from(self.model.base_ua)+u64::from(radio)+match self.twin.display(){Display::On=>u64::from(self.model.display_ua),Display::Off=>u64::from(self.ambient_ua),Display::Unavailable=>0}+if self.sensor_on{u64::from(self.model.sensor_ua)}else{0}
 }
 pub fn read(&self,q:Query)->Result<Reading,Error>{VirtualTransport{twin:self.twin.clone()}.read(q).map_err(|_|Error::Offline)}
 pub fn button(&mut self,b:Button)->Result<(),Error>{
  self.twin.press(b).map_err(|_|Error::Offline)?;self.discard_twin_events();self.emit(Event::Button(b));Ok(())
 }
 pub fn inject_sample(&mut self,v:Sensor)->Result<(),Error>{
  if self.charge==0{return Err(Error::Offline)}
  if !self.sensor_on{return Err(Error::SensorDisabled)}
  if !v.valid(){return Err(Error::Invalid)}
  let at=self.now();push_bounded(&mut self.samples,Sample{at,value:v},MAX_HISTORY,&mut self.dropped_samples);Ok(())
 }
 pub fn notify(&mut self,text:&str)->Result<(),Error>{
  if self.session().is_none(){return Err(Error::Offline)}
  if text.is_empty()||text.len()>160{return Err(Error::Invalid)}
  let at=self.now();push_bounded(&mut self.notifications,Notification{at,text:text.to_owned()},MAX_NOTIFICATIONS,&mut self.dropped_notifications);
  self.emit(Event::Notification);self.emit(Event::Haptic);Ok(())
 }
 pub fn alarm(&mut self,delay:u64)->Result<u64,Error>{
  if self.charge==0{return Err(Error::Offline)}
  if delay==0||delay>604800{return Err(Error::Invalid)}
  if self.alarms.len()>=MAX_ALARMS{return Err(Error::Capacity)}
  let due=self.now().checked_add(delay).ok_or(Error::Overflow)?;
  let id=self.next_alarm;self.next_alarm=id.checked_add(1).ok_or(Error::Overflow)?;
  self.alarms.insert(id,due);Ok(id)
 }
 pub fn cancel_alarm(&mut self,id:u64)->bool{self.alarms.remove(&id).is_some()}
 /// Virtual wall-clock advances even with zero charge; no alarm is replayed after recharge.
 pub fn advance(&mut self,seconds:u64)->Result<(),Error>{
  if seconds>MAX_ADVANCE{return Err(Error::Invalid)}
  self.now().checked_add(seconds).ok_or(Error::Overflow)?;
  for _ in 0..seconds{
   let access=self.profile()==Profile::FullAccess;let current=self.current_ua();
   self.charge=self.charge.saturating_sub(current);
   self.twin.advance(1).map_err(|_|Error::Core)?;self.discard_twin_events();
   if access&&self.profile()!=Profile::FullAccess{self.emit(Event::AccessEnded);}
   self.sync_battery()?;
   let now=self.now();let due:Vec<_>=self.alarms.iter().filter_map(|(&id,&t)|(t<=now).then_some(id)).collect();
   for id in due{self.alarms.remove(&id);if self.charge>0{self.emit(Event::AlarmFired(id));self.emit(Event::Haptic);}else{self.emit(Event::AlarmMissed(id));}}
  }
  Ok(())
 }
 /// Persistent synthetic subsystem state only. Does not store sessions, access or event log.
 pub fn snapshot(&self)->Snapshot{
  Snapshot{taken_at:self.now(),model:self.model,charge:self.charge,display:self.twin.display(),sensor_on:self.sensor_on,ambient_ua:self.ambient_ua,samples:self.samples.clone(),notifications:self.notifications.clone(),alarms:self.alarms.clone(),next_alarm:self.next_alarm,dropped_samples:self.dropped_samples,dropped_notifications:self.dropped_notifications}
 }
 /// Restore offline; retain current clock and session counter. Rebase remaining alarm delays.
 pub fn restore(&mut self,s:&Snapshot)->Result<(),Error>{
  if self.session().is_some(){return Err(Error::Connected)}
  if s.taken_at>self.now(){return Err(Error::Invalid)}
  let now=self.now();let mut alarms=BTreeMap::new();
  for (&id,&due) in &s.alarms{let delay=due.checked_sub(s.taken_at).ok_or(Error::Invalid)?;alarms.insert(id,now.checked_add(delay).ok_or(Error::Overflow)?);}
  self.model=s.model;self.charge=s.charge;self.sensor_on=s.sensor_on;self.ambient_ua=s.ambient_ua;self.samples=s.samples.clone();self.notifications=s.notifications.clone();self.alarms=alarms;self.next_alarm=self.next_alarm.max(s.next_alarm);
  self.dropped_samples=s.dropped_samples;self.dropped_notifications=s.dropped_notifications;
  self.display(s.display);self.sync_battery()?;self.emit(Event::SnapshotRestored);Ok(())
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 fn connected()->(Device,u64){let mut d=Device::default();let s=d.connect().unwrap();(d,s)}
 fn has(d:&Device,e:Event)->bool{d.events().iter().any(|v|v.event==e)}
 #[test]fn synthetic_charge_exact(){let mut d=Device::new(PowerModel::default(),100).unwrap();let before=d.remaining_uas();let current=d.current_ua();d.advance(60).unwrap();assert_eq!(before-d.remaining_uas(),current*60);}
 #[test]fn profile_current_order(){let(mut d,s)=connected();d.set_profile(Profile::Economy).unwrap();let low=d.current_ua();d.set_profile(Profile::Normal).unwrap();let normal=d.current_ua();d.full_access(s,true,60).unwrap();assert!(low<normal&&normal<d.current_ua());}
 #[test]fn expiry_splits_power(){let(mut d,s)=connected();let low=d.current_ua();d.full_access(s,true,2).unwrap();let high=d.current_ua();let before=d.remaining_uas();d.advance(5).unwrap();assert_eq!(before-d.remaining_uas(),2*high+3*low);assert!(has(&d,Event::AccessEnded));}
 #[test]fn screen_and_sensor_load(){let mut d=Device::default();let base=d.current_ua();d.display(Display::On);assert_eq!(d.current_ua()-base,5000);d.sensor_enabled(true);assert_eq!(d.current_ua()-base,6500);}
 #[test]fn disabled_sensor_rejected(){let mut d=Device::default();assert_eq!(d.inject_sample(Sensor::HeartRate(70)),Err(Error::SensorDisabled));assert!(d.samples().is_empty());}
 #[test]fn invalid_sensor(){let mut d=Device::default();d.sensor_enabled(true);assert_eq!(d.inject_sample(Sensor::SpO2(101)),Err(Error::Invalid));assert_eq!(d.inject_sample(Sensor::HeartRate(0)),Err(Error::Invalid));}
 #[test]fn history_bounded(){let mut d=Device::default();d.sensor_enabled(true);for i in 0..300{d.inject_sample(Sensor::Steps(i)).unwrap();}assert_eq!(d.samples().len(),MAX_HISTORY);assert_eq!(d.losses().0,44);assert_eq!(d.samples().front().unwrap().value,Sensor::Steps(44));}
 #[test]fn notification_requires_connection(){let mut d=Device::default();assert_eq!(d.notify("example"),Err(Error::Offline));}
 #[test]fn notifications_bounded(){let(mut d,_)=connected();for _ in 0..40{d.notify("synthetic").unwrap();}assert_eq!(d.notifications().len(),32);assert_eq!(d.losses().1,8);assert!(has(&d,Event::Haptic));}
 #[test]fn oversized_notification(){let(mut d,_)=connected();assert_eq!(d.notify(&"x".repeat(161)),Err(Error::Invalid));}
 #[test]fn alarm_offline_radio(){let mut d=Device::default();let a=d.alarm(5).unwrap();d.advance(4).unwrap();assert!(!has(&d,Event::AlarmFired(a)));d.advance(1).unwrap();assert!(has(&d,Event::AlarmFired(a)));assert_eq!(d.alarm_count(),0);}
 #[test]fn alarm_limit_and_cancel(){let mut d=Device::default();let a=d.alarm(1).unwrap();for _ in 1..MAX_ALARMS{d.alarm(1).unwrap();}assert_eq!(d.alarm(1),Err(Error::Capacity));assert!(d.cancel_alarm(a));assert!(d.alarm(1).is_ok());}
 #[test]fn battery_depletion(){let mut m=PowerModel::default();m.capacity_uah=1;m.base_ua=4000;let mut d=Device::new(m,100).unwrap();d.connect().unwrap();d.advance(1).unwrap();assert_eq!(d.battery(),0);assert_eq!(d.session(),None);assert_eq!(d.current_ua(),0);assert!(has(&d,Event::PowerOff));}
 #[test]fn missed_alarm_not_replayed(){let mut d=Device::default();let a=d.alarm(1).unwrap();d.set_charge_percent(0).unwrap();d.advance(1).unwrap();assert!(has(&d,Event::AlarmMissed(a)));d.set_charge_percent(50).unwrap();d.advance(1).unwrap();assert!(!has(&d,Event::AlarmFired(a)));assert_eq!(d.session(),None);}
 #[test]fn restore_blocks_connected(){let(mut d,_)=connected();let s=d.snapshot();assert_eq!(d.restore(&s),Err(Error::Connected));}
 #[test]fn restore_rebases_alarm(){let mut d=Device::default();let a=d.alarm(5).unwrap();let s=d.snapshot();d.cancel_alarm(a);d.advance(10).unwrap();d.restore(&s).unwrap();d.advance(4).unwrap();assert!(!has(&d,Event::AlarmFired(a)));d.advance(1).unwrap();assert!(has(&d,Event::AlarmFired(a)));}
 #[test]fn restore_never_revives_session(){let(mut d,old)=connected();d.full_access(old,true,60).unwrap();let s=d.snapshot();d.disconnect();d.restore(&s).unwrap();assert_eq!(d.session(),None);assert_ne!(d.profile(),Profile::FullAccess);let new=d.connect().unwrap();assert_ne!(new,old);assert_eq!(d.full_access(old,true,60),Err(Error::Unauthorized));}
 #[test]fn bounded_event_log(){let(mut d,_)=connected();for _ in 0..300{d.notify("x").unwrap();}assert_eq!(d.events().len(),MAX_EVENTS);assert!(d.losses().2>0);}
 #[test]fn invalid_advance_preserves_state(){let mut d=Device::default();let before=d.remaining_uas();assert_eq!(d.advance(MAX_ADVANCE+1),Err(Error::Invalid));assert_eq!(d.now(),0);assert_eq!(d.remaining_uas(),before);}
 #[test]fn battery_transport_matches(){let(mut d,_)=connected();d.set_charge_percent(37).unwrap();assert_eq!(d.read(Query::Battery).unwrap().value,ls16_core_transport::Datum::Percent(37));}
}

pub mod studio;
