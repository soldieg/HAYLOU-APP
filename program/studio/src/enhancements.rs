//! H006b: deterministic auto-clock, replay filtering and coverage.
use super::{History,Mode};
use ls16_protocol_model::{Evidence,DYNAMIC,classify};
use ls16_protocol_extended::ScreenGet;
use ls16_protocol_replay::unhex;
use std::{collections::BTreeSet,time::Duration};
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ReplayFilter{All,Interpreted,Partial,Opaque,Empty,Rejected}
impl ReplayFilter{
 pub const ALL:[Self;6]=[Self::All,Self::Interpreted,Self::Partial,Self::Opaque,Self::Empty,Self::Rejected];
 pub fn label(self)->&'static str{match self{Self::All=>"Todas",Self::Interpreted=>"Interpretadas",Self::Partial=>"Parciais",Self::Opaque=>"Opacas",Self::Empty=>"Vazias",Self::Rejected=>"Rejeitadas"}}
 fn matches(self,e:Option<Evidence>)->bool{match self{Self::All=>true,Self::Interpreted=>e==Some(Evidence::SdkAndCapture),Self::Partial=>e==Some(Evidence::Partial),Self::Opaque=>e==Some(Evidence::Opaque),Self::Empty=>e==Some(Evidence::Empty),Self::Rejected=>e.is_none()}}
}
#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct Coverage{
 pub observations:usize,pub distinct_gets:usize,pub interpreted_gets:usize,pub dynamic_gets:usize,
 pub interpreted:usize,pub partial:usize,pub opaque:usize,pub empty:usize,pub rejected:usize,
}
impl History{
 pub fn filtered(&self,text:&str,filter:ReplayFilter)->Vec<usize>{
  let q=text.trim().to_ascii_lowercase();
  self.labels.iter().enumerate().filter_map(|(i,label)|{
   let r=&self.data["observations"][i];
   let matches=q.is_empty()||label.to_ascii_lowercase().contains(&q)||r["request_hex"].as_str().is_some_and(|v|unhex(v).ok().is_some_and(|b|!ls16_protocol_history_v4::private_request(&b))&&v.to_ascii_lowercase().contains(&q));
   (matches&&filter.matches(self.evidence[i])).then_some(i)
  }).collect()
 }
 pub fn coverage(&self)->Coverage{
  let mut c=Coverage::default();let mut keys=BTreeSet::new();let mut typed=BTreeSet::new();let mut dyns=BTreeSet::new();
  for(i,r)in self.data["observations"].as_array().unwrap().iter().enumerate(){
   c.observations+=1;
   // Archive valida hexadecimal estrito. A caixa das letras não altera o pacote.
   let tx=r["request_hex"].as_str().unwrap_or("").to_ascii_lowercase();
   keys.insert(tx.clone());
   match self.evidence[i]{
    Some(Evidence::SdkAndCapture)=>{c.interpreted+=1;typed.insert(tx.clone());}
    Some(Evidence::Partial)=>{c.partial+=1;typed.insert(tx.clone());}
    Some(Evidence::Opaque)=>c.opaque+=1,
    Some(Evidence::Empty)=>c.empty+=1,
    None=>c.rejected+=1
   }
   if matches!(self.evidence[i],Some(Evidence::SdkAndCapture|Evidence::Partial))&&unhex(&tx).ok().is_some_and(|v|classify(&v).is_some_and(|k|DYNAMIC.contains(&k))||ScreenGet::classify(&v).is_some()){dyns.insert(tx);}
  }
  c.distinct_gets=keys.len();c.interpreted_gets=typed.len();c.dynamic_gets=dyns.len();c
 }
}
/// Manual by default. Clamp each wall-clock gap to 60 seconds to avoid unbounded catch-up
/// after a suspended desktop. Time spent in replay and while disabled never accumulates.
#[derive(Debug,Default)]
pub struct AutoClock{enabled:bool,speed:u32,millis:u64}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Tick{pub seconds:u64,pub skipped_wall_seconds:u64}
impl AutoClock{
 pub fn configure(&mut self,enabled:bool,speed:u32){
  let speed=match speed{1|10|60=>speed,_=>1};
  if self.enabled!=enabled||self.speed!=speed{self.millis=0;}
  self.enabled=enabled;self.speed=speed;
 }
 pub fn reset(&mut self){self.millis=0;}
 pub fn tick(&mut self,mode:Mode,elapsed:Duration)->Tick{
  if !self.enabled||mode!=Mode::Virtual{self.reset();return Tick{seconds:0,skipped_wall_seconds:0};}
  let clamped=elapsed.min(Duration::from_secs(60));
  let skipped=elapsed.saturating_sub(clamped).as_secs();
  let ms=clamped.as_millis() as u64;
  self.millis+=ms*u64::from(self.speed);
  let seconds=self.millis/1000;self.millis%=1000;
  Tick{seconds,skipped_wall_seconds:skipped}
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn default_manual(){let mut c=AutoClock::default();assert_eq!(c.tick(Mode::Virtual,Duration::from_secs(10)).seconds,0);}
 #[test]fn fractional_tick(){let mut c=AutoClock::default();c.configure(true,1);assert_eq!(c.tick(Mode::Virtual,Duration::from_millis(600)).seconds,0);assert_eq!(c.tick(Mode::Virtual,Duration::from_millis(400)).seconds,1);}
 #[test]fn speed(){let mut c=AutoClock::default();c.configure(true,10);assert_eq!(c.tick(Mode::Virtual,Duration::from_secs(2)).seconds,20);}
 #[test]fn replay_resets(){let mut c=AutoClock::default();c.configure(true,1);c.tick(Mode::Virtual,Duration::from_millis(600));assert_eq!(c.tick(Mode::Replay,Duration::from_secs(60)).seconds,0);assert_eq!(c.tick(Mode::Virtual,Duration::from_millis(400)).seconds,0);}
 #[test]fn suspended_gap_bounded(){let mut c=AutoClock::default();c.configure(true,60);assert_eq!(c.tick(Mode::Virtual,Duration::from_secs(600)),Tick{seconds:3600,skipped_wall_seconds:540});}
 #[test]fn changed_speed_resets(){let mut c=AutoClock::default();c.configure(true,1);c.tick(Mode::Virtual,Duration::from_millis(900));c.configure(true,10);assert_eq!(c.tick(Mode::Virtual,Duration::from_millis(10)).seconds,0);}
}
