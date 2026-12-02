//! H005a: synthetic settings transactions and fault injection. No physical IO.
use ls16_digital_twin::Twin;
use ls16_core_transport::{Query,Reading,ReadTransport,VirtualTransport};
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Fault { Timeout, Disconnect, Truncated, Corrupted }
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Settings {pub brightness:u8,pub display_secs:u8,pub metric:bool,pub hour24:bool}
impl Default for Settings {fn default()->Self{Self{brightness:50,display_secs:5,metric:true,hour24:true}}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum LabError {Invalid,Offline,Unauthorized,Timeout,UnknownOutcome,Malformed,ReadFailed,ReconcileRequired,Stale}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Snapshot {settings:Settings,epoch:u64}
pub struct Lab {pub transport:VirtualTransport,settings:Settings,pending:bool,epoch:u64,fault:Option<Fault>}
impl Default for Lab {fn default()->Self{Self{transport:VirtualTransport{twin:Twin::default()},settings:Settings::default(),pending:false,epoch:0,fault:None}}}
impl Lab {
 pub fn connect(&mut self)->Result<u64,LabError>{self.transport.twin.connect().map_err(|_|LabError::Offline)}
 pub fn disconnect(&mut self){self.transport.twin.disconnect();}
 pub fn inject(&mut self,f:Fault){self.fault=Some(f);}
 pub fn read(&mut self,q:Query)->Result<Reading,LabError>{
  match self.fault.take(){
   Some(Fault::Timeout)=>Err(LabError::Timeout),
   Some(Fault::Disconnect)=>{self.disconnect();Err(LabError::Offline)},
   Some(Fault::Truncated|Fault::Corrupted)=>Err(LabError::Malformed),
   None=>self.transport.read(q).map_err(|_|LabError::ReadFailed)
  }
 }
 pub fn settings(&self)->Result<Settings,LabError>{if self.transport.twin.session().is_none(){Err(LabError::Offline)}else if self.pending{Err(LabError::ReconcileRequired)}else{Ok(self.settings)}}
 pub fn reconcile(&mut self)->Result<Settings,LabError>{if self.transport.twin.session().is_none(){return Err(LabError::Offline)}self.pending=false;Ok(self.settings)}
 pub fn snapshot(&self)->Result<Snapshot,LabError>{Ok(Snapshot{settings:self.settings()?,epoch:self.epoch})}
 pub fn apply(&mut self,session:u64,authorized:bool,new:Settings)->Result<Settings,LabError>{
  if self.transport.twin.session()!=Some(session)||!authorized{return Err(LabError::Unauthorized)}
  if self.pending{return Err(LabError::ReconcileRequired)}
  if new.brightness>100||!(1..=60).contains(&new.display_secs){return Err(LabError::Invalid)}
  let next=self.epoch.checked_add(1).ok_or(LabError::Invalid)?;
  match self.fault.take(){
   Some(Fault::Disconnect)=>{self.disconnect();Err(LabError::Offline)},
   Some(Fault::Timeout)=>{self.settings=new;self.epoch=next;self.pending=true;Err(LabError::UnknownOutcome)},
   Some(Fault::Truncated|Fault::Corrupted)=>Err(LabError::Malformed),
   None=>{self.settings=new;self.epoch=next;Ok(self.settings)}
  }
 }
 /// Restore only immediately preceding synthetic revision; never a physical backup.
 pub fn restore(&mut self,session:u64,authorized:bool,s:Snapshot)->Result<Settings,LabError>{
  if s.epoch.checked_add(1)!=Some(self.epoch){return Err(LabError::Stale)}
  self.apply(session,authorized,s.settings)
 }
}
#[cfg(test)]mod tests{
use super::*;
fn lab()->(Lab,u64){let mut l=Lab::default();let id=l.connect().unwrap();(l,id)}
fn changed()->Settings{Settings{brightness:20,display_secs:10,metric:false,hour24:false}}
#[test]fn transaction(){let(mut l,id)=lab();assert_eq!(l.apply(id,true,changed()),Ok(changed()));assert_eq!(l.settings(),Ok(changed()));}
#[test]fn denied(){let(mut l,id)=lab();assert_eq!(l.apply(id,false,changed()),Err(LabError::Unauthorized));assert_eq!(l.settings(),Ok(Settings::default()));}
#[test]fn invalid(){let(mut l,id)=lab();let mut s=changed();s.brightness=101;assert_eq!(l.apply(id,true,s),Err(LabError::Invalid));}
#[test]fn invalid_duration(){let(mut l,id)=lab();let mut s=changed();s.display_secs=0;assert_eq!(l.apply(id,true,s),Err(LabError::Invalid));}
#[test]fn stale_session(){let(mut l,id)=lab();l.disconnect();let new=l.connect().unwrap();assert_ne!(id,new);assert_eq!(l.apply(id,true,changed()),Err(LabError::Unauthorized));}
#[test]fn uncertain(){let(mut l,id)=lab();l.inject(Fault::Timeout);assert_eq!(l.apply(id,true,changed()),Err(LabError::UnknownOutcome));assert_eq!(l.settings(),Err(LabError::ReconcileRequired));assert_eq!(l.apply(id,true,Settings::default()),Err(LabError::ReconcileRequired));assert_eq!(l.reconcile(),Ok(changed()));}
#[test]fn no_auto_replay(){let(mut l,id)=lab();l.inject(Fault::Disconnect);assert_eq!(l.apply(id,true,changed()),Err(LabError::Offline));l.connect().unwrap();assert_eq!(l.settings(),Ok(Settings::default()));}
#[test]fn restore(){let(mut l,id)=lab();let s=l.snapshot().unwrap();l.apply(id,true,changed()).unwrap();assert_eq!(l.restore(id,true,s),Ok(Settings::default()));assert_eq!(l.restore(id,true,s),Err(LabError::Stale));}
#[test]fn corrupt(){let(mut l,id)=lab();l.inject(Fault::Corrupted);assert_eq!(l.apply(id,true,changed()),Err(LabError::Malformed));assert_eq!(l.settings(),Ok(Settings::default()));}
#[test]fn read_timeout(){let(mut l,_)=lab();l.inject(Fault::Timeout);assert_eq!(l.read(Query::Battery),Err(LabError::Timeout));assert!(l.read(Query::Battery).is_ok());}
#[test]fn read_truncated(){let(mut l,_)=lab();l.inject(Fault::Truncated);assert_eq!(l.read(Query::Model),Err(LabError::Malformed));}
#[test]fn reconcile_offline(){let(mut l,id)=lab();l.inject(Fault::Timeout);let _=l.apply(id,true,changed());l.disconnect();assert_eq!(l.reconcile(),Err(LabError::Offline));l.connect().unwrap();assert_eq!(l.reconcile(),Ok(changed()));}
}
