//! Read-only offline transport, preserving source, session and faults.
//! Historical selection is exact; no retries, live fallback, or device adapter.
#![forbid(unsafe_code)]
use ls16_protocol_core_v1::{parse_mode,parse_response,unhex,HexPolicy,Error as FrameError};
use ls16_protocol_history_v4 as history;
use ls16_protocol_extended as extended;
use ls16_protocol_model::Evidence;
use ls16_virtual_peripheral_h013 as lab;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},fmt,fs::File,io::Read,path::Path};

pub const PIN:&str="1d84bd1c7846ecb54b85048eb444c31009ab2939e4a2408f3a3480623eceb5a7";
pub const MAX_BYTES:usize=2*1024*1024;
pub const MAX_ROWS:usize=4096;
fn digest(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Fault{Io,Limit,Schema,MissingSelection,DuplicateSelection,WrongRequest,MalformedRequest(FrameError),MalformedResponse(FrameError),Integrity,Unsupported,UnexpectedSelection,WrongSource,UnverifiedContext,MissingContext,AmbiguousContext,MalformedContext,Conflict,Decode(extended::Error),Virtual(lab::Fault),Studio(StudioFault)}
impl fmt::Display for Fault{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{write!(f,"{self:?}")}}
impl std::error::Error for Fault{}
#[derive(Clone,Eq,PartialEq)]
pub enum Source{
 Historical{archive_sha256:String,pinned:bool,observation_id:String,response_sha256:String},
 Synthetic{instance:u64,generation:u64},
 StudioSynthetic{instance:u64,generation:u64}
}
impl fmt::Debug for Source{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{match self{
 Self::Historical{pinned,..}=>f.debug_struct("Historical").field("pinned",pinned).finish_non_exhaustive(),
 Self::Synthetic{instance,generation}=>f.debug_struct("Synthetic").field("instance",instance).field("generation",generation).finish(),
 Self::StudioSynthetic{instance,generation}=>f.debug_struct("StudioSynthetic").field("instance",instance).field("generation",generation).finish()
}}}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Wire{Empty,Payload,OpaqueInjection}
#[derive(Clone,Eq,PartialEq)]
pub struct Reading{request:Vec<u8>,response:Vec<u8>,source:Source,wire:Wire}
impl fmt::Debug for Reading{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.debug_struct("Reading").field("source",&self.source).field("wire",&self.wire).finish_non_exhaustive()}}
impl Reading{
 pub fn request(&self)->&[u8]{&self.request}
 pub fn response(&self)->&[u8]{&self.response}
 pub fn source(&self)->&Source{&self.source}
 pub fn wire(&self)->Wire{self.wire}
}
pub struct Request<'a>{pub bytes:&'a[u8],pub selection:Option<&'a str>}
pub trait ReadTransport{fn read(&mut self,request:Request<'_>)->Result<Reading,Fault>;}
#[derive(Clone,Eq,PartialEq)]struct Locator{capture:String,sha:String,bin:String,index:u64}
fn locator(row:&Value)->Option<Locator>{
 let capture=row["capture"].as_str()?;let sha=row["capture_sha256"].as_str()?;let bin=row["bin_sha256"].as_str()?;let index=row["request_index"].as_u64()?;
 if capture.is_empty()||sha.len()!=64||bin.len()!=64||!sha.bytes().all(|v|v.is_ascii_hexdigit())||!bin.bytes().all(|v|v.is_ascii_hexdigit())||row["id"].as_str()?!=format!("{sha}:{index}"){return None}
 Some(Locator{capture:capture.into(),sha:sha.into(),bin:bin.into(),index})
}
impl Locator{fn same_capture(&self,b:&Self)->bool{self.capture==b.capture&&self.sha==b.sha&&self.bin==b.bin}}
struct Record{reading:Reading,loc:Option<Locator>}
pub struct Archive{data:Value,records:Vec<Record>,ids:BTreeMap<String,usize>,digest:String,pinned:bool}
impl Archive{
 pub fn load(path:&Path)->Result<Self,Fault>{
  let f=File::open(path).map_err(|_|Fault::Io)?;let mut b=Vec::new();f.take((MAX_BYTES+1)as u64).read_to_end(&mut b).map_err(|_|Fault::Io)?;Self::from_bytes(&b)
 }
 pub fn from_bytes(b:&[u8])->Result<Self,Fault>{
  if b.len()>MAX_BYTES{return Err(Fault::Limit)}
  let data:Value=serde_json::from_slice(b).map_err(|_|Fault::Schema)?;
  if data["schema"]!="ls16-replay-v1"{return Err(Fault::Schema)}
  let rows=data["observations"].as_array().ok_or(Fault::Schema)?;
  if rows.is_empty()||rows.len()>MAX_ROWS{return Err(Fault::Limit)}
  let dg=digest(b);let pinned=dg==PIN;
  let mut ids=BTreeMap::new();let mut records=Vec::with_capacity(rows.len());
  for (i,row) in rows.iter().enumerate(){
   let id=row["id"].as_str().filter(|s|!s.is_empty()&&s.len()<=256).ok_or(Fault::MissingSelection)?;
   if ids.insert(id.to_owned(),i).is_some(){return Err(Fault::DuplicateSelection)}
   let tx=unhex(row["request_hex"].as_str().ok_or(Fault::Schema)?,HexPolicy::StrictDigits).map_err(|_|Fault::Integrity)?;
   let f=parse_mode(&tx,0x70).map_err(Fault::MalformedRequest)?;
   let rx=unhex(row["response_hex"].as_str().ok_or(Fault::Schema)?,HexPolicy::StrictDigits).map_err(|_|Fault::Integrity)?;
   let response=parse_response(&rx,f.opcode,0x80).map_err(Fault::MalformedResponse)?;
   let d=digest(&rx);
   if row["response_sha256"].as_str()!=Some(d.as_str()){return Err(Fault::Integrity)}
   let empty=response.body.is_empty();
   if let Some(v)=row.get("empty_frame_body"){if v.as_bool()!=Some(empty){return Err(Fault::Integrity)}}
   let loc=locator(row);
   if pinned&&loc.is_none(){return Err(Fault::Integrity)}
   let source=Source::Historical{archive_sha256:dg.clone(),pinned,observation_id:id.into(),response_sha256:d};
   records.push(Record{reading:Reading{request:tx,response:rx,source,wire:if empty{Wire::Empty}else{Wire::Payload}},loc});
  }
  Ok(Self{data,records,ids,digest:dg,pinned})
 }
 pub fn len(&self)->usize{self.records.len()}
 pub fn is_empty(&self)->bool{self.records.is_empty()}
 pub fn pinned(&self)->bool{self.pinned}
 pub fn data(&self)->&Value{&self.data}
 pub fn reader(&self)->Replay<'_>{Replay(self)}
 pub fn read_index(&self,i:usize)->Result<Reading,Fault>{
  let r=self.records.get(i).ok_or(Fault::MissingSelection)?;
  let Source::Historical{observation_id,..}=&r.reading.source else{return Err(Fault::WrongSource)};
  self.reader().read(Request{bytes:r.reading.request(),selection:Some(observation_id)})
 }
 fn bound(&self,r:&Reading)->Result<&Record,Fault>{
  let Source::Historical{archive_sha256,observation_id,..}=&r.source else{return Err(Fault::WrongSource)};
  if archive_sha256!=&self.digest{return Err(Fault::WrongSource)}
  let index=self.ids.get(observation_id).ok_or(Fault::MissingSelection)?;
  let row=&self.records[*index];
  if row.reading!=*r{return Err(Fault::Integrity)}
  Ok(row)
 }
 fn count_context(&self,r:&Reading,kind:ContextKind)->Result<Reading,Fault>{
  let row=self.bound(r)?;
  if !self.pinned{return Err(Fault::UnverifiedContext)}
  let loc=row.loc.as_ref().ok_or(Fault::MalformedContext)?;
  let mut selected=None;
  for c in &self.records{
   let Some(other)=&c.loc else{continue};
   if !loc.same_capture(other)||other.index>=loc.index{continue}
   let compatible=match kind{
    ContextKind::Activity=>history::same_window(r.request(),c.reading.request()),
    ContextKind::Reminders=>c.reading.request()==REMINDER_COUNT&&other.index.checked_add(1)==Some(loc.index)
   };
   if compatible{
    if selected.is_some(){return Err(Fault::AmbiguousContext)}
    selected=Some(c.reading.clone());
   }
  }
  selected.ok_or(Fault::MissingContext)
 }
 pub fn activity_context(&self,r:&Reading)->Result<Reading,Fault>{
  if !history::is_activity(r.request()){return Err(Fault::WrongRequest)}
  self.count_context(r,ContextKind::Activity)
 }
 pub fn reminder_context(&self,r:&Reading)->Result<ReminderContext,Fault>{
  if r.request()!=REMINDER_LIST{return Err(Fault::WrongRequest)}
  let count=self.count_context(r,ContextKind::Reminders)?;
  let body=parse_response(count.response(),0x9c,0x80).map_err(Fault::MalformedResponse)?.body;
  let value=classify_reminder(body,r.wire())?;
  Ok(ReminderContext{count:count.source,value})
 }
 pub fn decode(&self,r:&Reading)->Result<extended::Decoded,Fault>{
  self.bound(r)?;
  if self.pinned&&history::is_activity(r.request()){
   match self.activity_context(r){
    Ok(c)=>return extended::interpret_counted_activity(r.request(),r.response(),c.request(),c.response()).map_err(Fault::Decode),
    Err(Fault::MissingContext|Fault::AmbiguousContext)=>{}, // remains opaque, never synthetic fallback
    Err(e)=>return Err(e)
   }
  }
  extended::interpret(r.request(),r.response()).map_err(Fault::Decode)
 }
 pub fn summary(&self)->Result<Value,Fault>{
  let(mut typed,mut partial,mut opaque,mut empty,mut rejected,mut zero_context,mut context_missing)=(0,0,0,0,0,0,0);
  let mut distinct=BTreeSet::new();let mut interpreted=BTreeSet::new();
  for i in 0..self.len(){
   let r=self.read_index(i)?;distinct.insert(r.request.clone());
   match self.decode(&r){
    Ok(v)=>match v.evidence{
     Evidence::SdkAndCapture=>{typed+=1;interpreted.insert(r.request.clone());},
     Evidence::Partial=>{partial+=1;interpreted.insert(r.request.clone());},
     Evidence::Opaque=>opaque+=1,Evidence::Empty=>empty+=1
    },Err(_)=>rejected+=1
   }
   if r.request()==REMINDER_LIST{match self.reminder_context(&r){
    Ok(c)if c.value==ReminderState::ExplicitZeroFromCountOnly=>zero_context+=1,
    _=>context_missing+=1
   }}
  }
  Ok(json!({"status":"pass","source":"historical_offline","pinned_h003":self.pinned,"records":self.len(),"exact_gets":distinct.len(),"typed_gets":interpreted.len(),"typed_records":typed+partial,"fully_interpreted_records":typed,"partial_records":partial,"opaque_records":opaque,"empty_records":empty,"rejected_records":rejected,"reminder_zero_context_pairs":zero_context,"reminder_context_not_zero_or_unavailable":context_missing,"physical_operations":0}))
 }
}
pub struct Replay<'a>(&'a Archive);
impl ReadTransport for Replay<'_>{
 fn read(&mut self,r:Request<'_>)->Result<Reading,Fault>{
  parse_mode(r.bytes,0x70).map_err(Fault::MalformedRequest)?;
  let id=r.selection.ok_or(Fault::MissingSelection)?;
  let i=self.0.ids.get(id).ok_or(Fault::MissingSelection)?;
  let a=&self.0.records[*i].reading;
  if a.request()!=r.bytes{return Err(Fault::WrongRequest)}
  Ok(a.clone())
 }
}
enum ContextKind{Activity,Reminders}
pub const REMINDER_COUNT:&[u8]=&[0x6f,0x9c,0x70,1,0,0,0x8f];
pub const REMINDER_LIST:&[u8]=&[0x6f,0x9c,0x70,1,0,2,0x8f];
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum ReminderState{ExplicitZeroFromCountOnly,PositiveCountEmptyUnresolved,PositiveCountPayloadUninterpreted}
#[derive(Clone,Debug,Eq,PartialEq)]pub struct ReminderContext{pub count:Source,pub value:ReminderState}
fn classify_reminder(b:&[u8],wire:Wire)->Result<ReminderState,Fault>{
 if b.len()!=2||b[0]>127{return Err(Fault::MalformedContext)}
 match(b[0],wire){
  (0,Wire::Empty)=>Ok(ReminderState::ExplicitZeroFromCountOnly),
  (0,_)=>Err(Fault::Conflict),
  (_,Wire::Empty)=>Ok(ReminderState::PositiveCountEmptyUnresolved),
  (_,_)=>Ok(ReminderState::PositiveCountPayloadUninterpreted)
 }
}
/// H013 bridge retains its full typed fault and its generation.
pub struct Virtual<'a>{peripheral:&'a mut lab::Peripheral,session:lab::Session}
impl<'a> Virtual<'a>{pub fn new(p:&'a mut lab::Peripheral,s:lab::Session)->Self{Self{peripheral:p,session:s}}}
impl ReadTransport for Virtual<'_>{
 fn read(&mut self,r:Request<'_>)->Result<Reading,Fault>{
  parse_mode(r.bytes,0x70).map_err(Fault::MalformedRequest)?;
  if r.selection.is_some(){return Err(Fault::UnexpectedSelection)}
  let a=self.peripheral.read(self.session,r.bytes).map_err(Fault::Virtual)?;
  let lab::Source::Synthetic{instance,generation}=a.source else{return Err(Fault::WrongSource)};
  let f=parse_response(&a.raw,r.bytes[1],0x80).map_err(Fault::MalformedResponse)?;
  let wire=if f.body.is_empty(){Wire::Empty}else if a.value==lab::Datum::Opaque{Wire::OpaqueInjection}else{Wire::Payload};
  Ok(Reading{request:r.bytes.to_vec(),response:a.raw,source:Source::Synthetic{instance,generation},wire})
 }
}
mod studio_bridge;
pub use studio_bridge::{StudioRead,StudioFault};
#[cfg(test)]mod tests;
