//! Contextual historical interpretation. Pin only the already-audited H003 corpus.
use serde_json::Value;
use ls16_protocol_extended::{Decoded,interpret,interpret_counted_activity};
use ls16_protocol_history_v4 as history;
use ls16_protocol_replay::{hash,replay_at,unhex};
pub(crate) const VERIFIED_H003:&str="1d84bd1c7846ecb54b85048eb444c31009ab2939e4a2408f3a3480623eceb5a7";
pub(crate) fn verified(bytes:&[u8])->bool{hash(bytes)==VERIFIED_H003}
fn locator(row:&Value)->Option<(&str,&str,&str,u64)>{
 let capture=row["capture"].as_str()?;let sha=row["capture_sha256"].as_str()?;let bin=row["bin_sha256"].as_str()?;let index=row["request_index"].as_u64()?;
 if capture.is_empty()||sha.len()!=64||bin.len()!=64||!sha.bytes().all(|x|x.is_ascii_hexdigit())||!bin.bytes().all(|x|x.is_ascii_hexdigit())||row["id"].as_str()?!=format!("{sha}:{index}"){return None}
 Some((capture,sha,bin,index))
}
fn context(data:&Value,row:&Value,tx:&[u8])->Option<(Vec<u8>,Vec<u8>)>{
 let (path,cap,bin,index)=locator(row)?;
 let mut found=None;
 for c in data["observations"].as_array()?{
  let Some((p,h,b,i))=locator(c)else{continue};
  if (p,h,b)!=(path,cap,bin)||i>=index{continue}
  let Ok(ct)=unhex(c["request_hex"].as_str().unwrap_or(""))else{continue};
  if !history::same_window(tx,&ct){continue}
  if found.is_some(){return None}
  let cr=replay_at(data,&ct,c["id"].as_str()?).ok()?;
  found=Some((ct,cr));
 }found
}
pub(crate) fn decode(data:&Value,row:&Value,tx:&[u8],rx:&[u8],trusted:bool)->Result<Decoded,ls16_protocol_extended::Error>{
 if trusted&&history::is_activity(tx){
  if let Some((ct,cr))=context(data,row,tx){
   if let Ok(v)=interpret_counted_activity(tx,rx,&ct,&cr){return Ok(v)}
  }
 }
 interpret(tx,rx)
}
#[cfg(test)]mod tests{
 use super::*;use serde_json::json;use ls16_protocol_model::Evidence;use ls16_protocol_replay::hex;
 fn fixture()->(Value,Vec<u8>,Vec<u8>){
  let tx=unhex("6fbe700b0002010801000000020000008f").unwrap();
  let ct=unhex("6fbe700b0000020801000000020000008f").unwrap();
  let rx=unhex("6fbe80040000010c018f").unwrap();let cr=unhex("6fbe8003000201018f").unwrap();
  let c="a".repeat(64);let b="b".repeat(64);
  let row=|idx:u64,t:&[u8],r:&[u8]|json!({"id":format!("{c}:{idx}"),"capture":"synthetic-local","capture_sha256":c,"bin_sha256":b,"request_index":idx,"name":"synthetic","request_hex":hex(t),"response_hex":hex(r),"response_sha256":hash(r)});
  (json!({"schema":"ls16-replay-v1","observations":[row(1,&ct,&cr),row(2,&tx,&rx)]}),tx,rx)
 }
 fn evidence(d:&Value,tx:&[u8],rx:&[u8],trusted:bool)->Evidence{decode(d,&d["observations"][1],tx,rx,trusted).unwrap().evidence}
 #[test]fn only_proven_context(){let(d,t,r)=fixture();assert_eq!(evidence(&d,&t,&r,true),Evidence::Partial);assert_eq!(evidence(&d,&t,&r,false),Evidence::Opaque);assert!(!verified(&serde_json::to_vec(&d).unwrap()));}
 #[test]fn missing_or_wrong_context(){let(d,t,r)=fixture();for key in ["capture","capture_sha256","bin_sha256","id","response_sha256","request_index","request_hex"]{let mut x=d.clone();x["observations"][0][key]=json!(null);assert_eq!(evidence(&x,&t,&r,true),Evidence::Opaque)}}
 #[test]fn ambiguous_count(){let(mut d,t,r)=fixture();let mut c=d["observations"][0].clone();c["request_index"]=json!(0);c["id"]=json!(format!("{}:0","a".repeat(64)));d["observations"].as_array_mut().unwrap().push(c);assert_eq!(evidence(&d,&t,&r,true),Evidence::Opaque);}
 #[test]fn count_not_before(){let(mut d,t,r)=fixture();d["observations"][0]["request_index"]=json!(3);d["observations"][0]["id"]=json!(format!("{}:3","a".repeat(64)));assert_eq!(evidence(&d,&t,&r,true),Evidence::Opaque);}
}
