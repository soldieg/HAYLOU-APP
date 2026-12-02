//! H004: read-only shared transport contract. No hardware adapter.
use ls16_digital_twin::Twin;
use ls16_protocol_replay::{frame,hash,replay_at};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub enum Query { Model, Firmware, Battery }
impl Query {
    pub const ALL:[Self;3]=[Self::Model,Self::Firmware,Self::Battery];
    pub fn request(self)->&'static [u8] {
        match self {
            Self::Model=>&[0x6f,0x03,0x70,1,0,0,0x8f],
            Self::Firmware=>&[0x6f,0x03,0x70,1,0,7,0x8f],
            Self::Battery=>&[0x6f,0x08,0x70,1,0,0,0x8f]
        }
    }
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum Datum { Text(String), Percent(u8) }
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum Provenance {
    Synthetic,
    Historical { observation_id:String, response_sha256:String }
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Reading {
    pub query:Query,pub raw:Vec<u8>,pub value:Datum,pub source:Provenance
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum ReadError { Disconnected, Unsupported, MissingSelection, BadFrame, BadValue, Replay(String) }
pub fn decode(query:Query,raw:&[u8])->Result<Datum,ReadError> {
    if !frame(raw,0x80)||raw[1]!=query.request()[1]{return Err(ReadError::BadFrame);}
    let body=&raw[5..raw.len()-1];
    match query {
        Query::Battery => match body {
            [p] if *p<=100=>Ok(Datum::Percent(*p)),
            _=>Err(ReadError::BadValue)
        },
        Query::Model|Query::Firmware=>{
            let selector=query.request()[5];
            if body.first()!=Some(&selector)||body.len()<2||!body[1..].iter().all(|b|b.is_ascii_alphanumeric()||*b==b'.'){return Err(ReadError::BadValue);}
            Ok(Datum::Text(String::from_utf8(body[1..].to_vec()).map_err(|_|ReadError::BadValue)?))
        }
    }
}
fn reading(query:Query,raw:Vec<u8>,source:Provenance)->Result<Reading,ReadError>{
    Ok(Reading{query,value:decode(query,&raw)?,raw,source})
}
pub trait ReadTransport {
    fn read(&mut self,query:Query)->Result<Reading,ReadError>;
}
pub struct VirtualTransport { pub twin:Twin }
impl ReadTransport for VirtualTransport {
    fn read(&mut self,query:Query)->Result<Reading,ReadError>{
        if self.twin.session().is_none(){return Err(ReadError::Disconnected);}
        let body=match query {
            Query::Battery=>vec![self.twin.battery()],
            Query::Model=>[&[0][..],b"LS16002"].concat(),
            Query::Firmware=>[&[7][..],b"V1.0.0R0.8T0.9H0.0B45"].concat(),
        };
        let mut raw=vec![0x6f,query.request()[1],0x80];
        raw.extend_from_slice(&(body.len() as u16).to_le_bytes());
        raw.extend(body);raw.push(0x8f);
        reading(query,raw,Provenance::Synthetic)
    }
}
pub struct ReplayTransport<'a> {
    dataset:&'a Value,
    selected:BTreeMap<Query,String>
}
impl<'a> ReplayTransport<'a>{
    pub fn new(dataset:&'a Value)->Self{Self{dataset,selected:BTreeMap::new()}}
    pub fn select(&mut self,q:Query,observation_id:&str){self.selected.insert(q,observation_id.into());}
}
impl ReadTransport for ReplayTransport<'_>{
    fn read(&mut self,query:Query)->Result<Reading,ReadError>{
        let id=self.selected.get(&query).ok_or(ReadError::MissingSelection)?;
        let raw=replay_at(self.dataset,query.request(),id).map_err(ReadError::Replay)?;
        let digest=hash(&raw);
        reading(query,raw,Provenance::Historical{observation_id:id.clone(),response_sha256:digest})
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use ls16_protocol_replay::hex;
    use serde_json::json;
    fn virtual_connected()->VirtualTransport{
        let mut twin=Twin::default();twin.connect().unwrap();VirtualTransport{twin}
    }
    fn dataset(query:Query,raw:&[u8])->Value{
        json!({"schema":"ls16-replay-v1","observations":[{"id":"fixture","request_hex":hex(query.request()),"response_hex":hex(raw),"response_sha256":hash(raw)}]})
    }
    #[test]fn virtual_requires_session(){let mut t=VirtualTransport{twin:Twin::default()};assert_eq!(t.read(Query::Battery),Err(ReadError::Disconnected));}
    #[test]fn virtual_updates_battery(){let mut t=virtual_connected();t.twin.inject_battery(37).unwrap();let r=t.read(Query::Battery).unwrap();assert_eq!(r.value,Datum::Percent(37));assert_eq!(r.source,Provenance::Synthetic);}
    #[test]fn battery_zero_breaks_session(){let mut t=virtual_connected();t.twin.inject_battery(0).unwrap();assert_eq!(t.read(Query::Battery),Err(ReadError::Disconnected));}
    #[test]fn exact_model_selector(){assert_eq!(decode(Query::Firmware,&[0x6f,3,0x80,2,0,0,b'A',0x8f]),Err(ReadError::BadValue));}
    #[test]fn bad_battery(){assert_eq!(decode(Query::Battery,&[0x6f,8,0x80,1,0,101,0x8f]),Err(ReadError::BadValue));}
    #[test]fn empty_not_zero(){assert_eq!(decode(Query::Battery,&[0x6f,8,0x80,0,0,0x8f]),Err(ReadError::BadValue));}
    #[test]fn wrong_mode(){assert_eq!(decode(Query::Battery,&[0x6f,8,0x70,1,0,50,0x8f]),Err(ReadError::BadFrame));}
    #[test]fn selection_required(){let data=json!({});let mut t=ReplayTransport::new(&data);assert_eq!(t.read(Query::Model),Err(ReadError::MissingSelection));}
    #[test]fn virtual_replay_parity(){
        let mut v=virtual_connected();
        for q in Query::ALL {
            let a=v.read(q).unwrap();let d=dataset(q,&a.raw);let mut r=ReplayTransport::new(&d);r.select(q,"fixture");let b=r.read(q).unwrap();
            assert_eq!(a.raw,b.raw);assert_eq!(a.value,b.value);assert_ne!(a.source,b.source);
        }
    }
    #[test]fn no_fallback(){let d=dataset(Query::Battery,&[0x6f,8,0x80,1,0,42,0x8f]);let mut r=ReplayTransport::new(&d);r.select(Query::Model,"fixture");assert!(matches!(r.read(Query::Model),Err(ReadError::Replay(_))));}
    #[test]fn invalid_digest(){let mut d=dataset(Query::Battery,&[0x6f,8,0x80,1,0,42,0x8f]);d["observations"][0]["response_sha256"]=json!("bad");let mut r=ReplayTransport::new(&d);r.select(Query::Battery,"fixture");assert!(matches!(r.read(Query::Battery),Err(ReadError::Replay(_))));}
}
