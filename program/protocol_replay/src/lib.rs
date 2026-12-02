//! Offline-only evidence import and replay. No BLE adapter or write transport.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::{BTreeMap, BTreeSet},fs,path::{Path,PathBuf}};

type R<T> = Result<T,String>;
fn err(e: impl std::fmt::Display) -> String { e.to_string() }
fn require(ok:bool, label:&str)->R<()> { if ok {Ok(())} else {Err(label.into())} }
pub fn hash(b:&[u8])->String { format!("{:x}",Sha256::digest(b)) }
pub fn hex(b:&[u8])->String { b.iter().map(|x|format!("{x:02x}")).collect() }
pub fn unhex(s:&str)->R<Vec<u8>> {
    require(s.is_ascii() && s.len()%2==0,"invalid hex")?;
    (0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).map_err(err)).collect()
}
pub fn frame(b:&[u8], mode:u8)->bool {
    b.len()>=6 && b[0]==0x6f && b[2]==mode && b[b.len()-1]==0x8f
        && usize::from(u16::from_le_bytes([b[3],b[4]]))==b.len()-6
}
fn strv<'a>(j:&'a Value,k:&str)->R<&'a str>{ j[k].as_str().ok_or_else(||format!("missing string {k}")) }
fn num(j:&Value,k:&str)->R<usize>{ j[k].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or_else(||format!("missing integer {k}")) }
fn arr<'a>(j:&'a Value,k:&str)->R<&'a [Value]>{ j[k].as_array().map(Vec::as_slice).ok_or_else(||format!("missing array {k}")) }
fn read_json(b:&[u8])->R<Value> {
    if b.starts_with(&[0xff,0xfe]) || b.starts_with(&[0xfe,0xff]) {
        require((b.len()-2)%2==0,"truncated UTF16")?;
        let le=b[0]==0xff;
        let u:Vec<u16>=b[2..].chunks_exact(2).map(|a|if le{u16::from_le_bytes([a[0],a[1]])}else{u16::from_be_bytes([a[0],a[1]])}).collect();
        serde_json::from_str(&String::from_utf16(&u).map_err(err)?).map_err(err)
    } else { serde_json::from_slice(b.strip_prefix(&[0xef,0xbb,0xbf]).unwrap_or(b)).map_err(err) }
}
fn local_name(name:&str)->R<&str>{
    require(!name.is_empty() && name!="." && name!=".." && !name.contains(['/', '\\', ':']) && Path::new(name).file_name().and_then(|s|s.to_str())==Some(name),"unsafe snapshot name")?; Ok(name)
}
#[derive(Debug,Clone)]
struct Block { kind:String, uuid:String, offset:usize, bytes:Vec<u8> }
fn verify_index(bin:&[u8], index:&Value)->R<Vec<Block>> {
    require(num(index,"binary_length")?==bin.len() && strv(index,"sha256")?.eq_ignore_ascii_case(&hash(bin)),"index metadata mismatch")?;
    let mut cursor=0; let mut blocks=Vec::new();
    for e in arr(index,"entries")? {
        let off=num(e,"offset")?; let size=num(e,"size")?;
        let end=off.checked_add(size).ok_or("index overflow")?;
        require(off==cursor && end<=bin.len(),"index gap/overlap/out of bounds")?;
        let chunk=&bin[off..end];
        require(strv(e,"sha256")?.eq_ignore_ascii_case(&hash(chunk)),"index block hash mismatch")?;
        blocks.push(Block{kind:strv(e,"kind")?.into(),uuid:strv(e,"uuid")?.into(),offset:off,bytes:chunk.to_vec()});
        cursor=end;
    }
    require(cursor==bin.len(),"index incomplete")?; Ok(blocks)
}
fn verified_capture(p:&Path,j:&Value)->R<(String,Vec<Block>)>{
    let s=&j["raw_snapshot"];
    let name=local_name(strv(s,"filename")?)?;
    let idx_name=local_name(strv(s,"index_name")?)?;
    let parent=p.parent().ok_or("missing capture parent")?;
    let bin=fs::read(parent.join(name)).map_err(err)?;
    let sha=hash(&bin);
    require(num(s,"bytes")?==bin.len() && strv(s,"sha256")?.eq_ignore_ascii_case(&sha),"snapshot metadata mismatch")?;
    let idx=read_json(&fs::read(parent.join(idx_name)).map_err(err)?)?;
    require(strv(&idx,"bin_filename")?==name,"index filename mismatch")?;
    Ok((sha,verify_index(&bin,&idx)?))
}
fn match_response<'a>(q:&'a Value, tx:&[u8])->R<Option<(&'a Value,Vec<u8>)>> {
    let mut matches=Vec::new();
    for rr in arr(q,"responses_since_command")? {
        let raw=unhex(strv(rr,"raw_hex")?)?;
        if raw.len()>=3 && raw[1]==tx[1] && raw[2]==0x80 {
            require(frame(&raw,0x80),"malformed matching response")?;
            require(num(rr,"bytes")?==raw.len(),"response byte count mismatch")?;
            matches.push((rr,raw));
        }
    }
    require(matches.len()<=1,"ambiguous multiple matching responses")?;
    let claimed=num(q,"responses_matching_opcode")?;
    require(claimed==matches.len(),"matching count mismatch")?;
    Ok(matches.pop())
}
fn prove_response(rr:&Value,raw:&[u8],j:&Value,blocks:&[Block])->R<usize>{
    let uuid=strv(rr,"char_uuid")?; let ts=strv(rr,"received_at_utc")?;
    require(!ts.is_empty(),"missing response timestamp")?;
    let mut count=0;
    for n in arr(j,"notifications")? {
        if n["uuid"].as_str()==Some(uuid) && n["received_at_utc"].as_str()==Some(ts)
            && n["hex"].as_str().and_then(|s|unhex(s).ok()).as_deref()==Some(raw) && num(n,"bytes").ok()==Some(raw.len()) { count+=1; }
    }
    require(count==1,"notification absent or ambiguous")?;
    let hits:Vec<_>=blocks.iter().filter(|b|b.kind=="ble_notification" && b.uuid.eq_ignore_ascii_case(uuid) && b.bytes==raw).collect();
    require(hits.len()==1,"indexed notification absent or ambiguous")?;
    Ok(hits[0].offset)
}
fn children(p:&Path)->R<Vec<PathBuf>>{
    let mut v=Vec::new();
    for e in fs::read_dir(p).map_err(err)? { let e=e.map_err(err)?; if !e.file_type().map_err(err)?.is_symlink(){v.push(e.path());} }
    v.sort(); Ok(v)
}
fn basename(p:&Path)->&str{p.file_name().and_then(|n|n.to_str()).unwrap_or("")}
fn relative(root:&Path,p:&Path)->String{p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\',"/")}
fn collect_sdk(root:&Path,p:&Path,out:&mut Vec<Value>)->R<()>{
    for x in children(p)? {
        if x.is_dir(){collect_sdk(root,&x,out)?;}else{
            let n=basename(&x);
            if n.ends_with(".java") && (n.starts_with("SDK_Get")||n.starts_with("SDK_Set")||n.starts_with("Get")||n.starts_with("Set")){
                let b=fs::read(&x).map_err(err)?;
                let family=if n.starts_with("SDK_Get")||n.starts_with("Get"){"GET"}else{"SET"};
                out.push(json!({"source":relative(root,&x),"filename":n,"family_hint":family,"sha256":hash(&b),"bytes":b.len(),"classification":"source_candidate_not_confirmed_on_LS16"}));
            }
        }
    } Ok(())
}
pub fn audit(root:&Path)->R<(Value,Value)>{
    let mut dirs=Vec::new();
    for d in children(root)? { if !d.is_dir(){continue;} let n=basename(&d);
        if n.starts_with("CAPTURA_FIRMWARE_RUST"){dirs.push(d);}
        else if n.starts_with("APLICATIVO_HAYLOU_LS16"){for x in children(&d)?{if x.is_dir()&&basename(&x).starts_with("CAPTURA_FIRMWARE_RUST"){dirs.push(x);}}}
    }
    dirs.sort();dirs.dedup();
    let mut sources=Vec::new();collect_sdk(root,&root.join("APK_STATIC_ANALYSIS"),&mut sources)?;
    let mut seen=BTreeSet::new();let mut catalog:BTreeMap<String,Value>=BTreeMap::new();
    let mut observations=Vec::new();let mut exclusions:BTreeMap<String,usize>=BTreeMap::new();
    let(mut unique,mut duplicates,mut indexed,mut invalid,mut total,mut gets,mut other,mut missing,mut empty)=(0,0,0,0,0,0,0,0,0);
    for d in dirs { for p in children(&d)? {
        let n=basename(&p); if !p.is_file()||!n.starts_with("LS16_RUST_")||!n.ends_with(".json")||n.ends_with("_INDEX.json"){continue;}
        let bytes=fs::read(&p).map_err(err)?;let digest=hash(&bytes);
        if !seen.insert(digest.clone()){duplicates+=1;continue;} unique+=1;
        let j=match read_json(&bytes){Ok(x)=>x,Err(_)=>{invalid+=1;*exclusions.entry("capture_json_invalid".into()).or_default()+=1;continue;}};
        let proof=verified_capture(&p,&j);
        if proof.is_ok(){indexed+=1;}else{*exclusions.entry("capture_index_unverified".into()).or_default()+=1;}
        let requests=match arr(&j,"requests"){Ok(x)=>x,Err(_)=>{invalid+=1;continue;}};
        for (request_index,q) in requests.iter().enumerate(){
            total+=1;
            let name=q["name"].as_str().unwrap_or("unknown");
            let tx=match strv(q,"hex").and_then(unhex){Ok(t)=>t,Err(_)=>{other+=1;continue;}};
            if !frame(&tx,0x70){other+=1;continue;} gets+=1;
            let key=hex(&tx);
            let entry=catalog.entry(key.clone()).or_insert_with(||json!({"request_hex":key,"names":[],"attempts":0,"verified_responses":0,"verified_empty":0,"missing_in_capture":0,"excluded":0}));
            let names=entry["names"].as_array_mut().unwrap(); if !names.iter().any(|v|v.as_str()==Some(name)){names.push(json!(name));}
            fn bump(v:&mut Value,k:&str){v[k]=json!(v[k].as_u64().unwrap_or(0)+1);}
            bump(entry,"attempts");
            let (bin_sha,blocks)=match &proof {Ok(x)=>x,Err(_)=>{bump(entry,"excluded");continue;}};
            if j["status"].as_str().is_some_and(|s|s.contains("incomplete")) || q["capture_incomplete"]==true {bump(entry,"excluded");*exclusions.entry("incomplete_marker".into()).or_default()+=1;continue;}
            let (rr,raw)=match match_response(q,&tx){
                Ok(Some(x))=>x, Ok(None)=>{missing+=1;bump(entry,"missing_in_capture");continue;}
                Err(e)=>{bump(entry,"excluded");*exclusions.entry(e).or_default()+=1;continue;}
            };
            let offset=match prove_response(rr,&raw,&j,blocks){Ok(x)=>x,Err(e)=>{bump(entry,"excluded");*exclusions.entry(e).or_default()+=1;continue;}};
            let is_empty=raw.len()==6;if is_empty{empty+=1;bump(entry,"verified_empty");}bump(entry,"verified_responses");
            observations.push(json!({"id":format!("{}:{}",digest,request_index),"request_hex":key,"response_hex":hex(&raw),"response_sha256":hash(&raw),"capture":relative(root,&p),"capture_sha256":digest,"bin_sha256":bin_sha,"index_offset":offset,"request_index":request_index,"name":name,"empty_frame_body":is_empty}));
        }
    }}
    let sdk_names:BTreeSet<_>=sources.iter().map(|v|v["filename"].as_str().unwrap_or("")).collect();
    let distinct_supported=catalog.values().filter(|v|v["verified_responses"].as_u64().unwrap_or(0)>0).count();
    let report=json!({"scope":"Offline production capture roots; exact full-index notification proof; source filenames only, no SDK semantics asserted. Private local report.","unique_capture_json":unique,"duplicate_json":duplicates,"verified_full_index":indexed,"invalid_json_or_requests":invalid,"requests_total":total,"valid_get_frames":gets,"non_get_or_invalid":other,"distinct_get_frames":catalog.len(),"distinct_get_frames_with_verified_response":distinct_supported,"verified_observations":observations.len(),"verified_empty_frame_bodies":empty,"missing_matching_frame_in_indexed_captures":missing,"sdk_source_files":sources.len(),"sdk_distinct_filenames":sdk_names.len(),"exclusions":exclusions,"catalog":catalog.values().collect::<Vec<_>>(),"sdk_sources":sources});
    let replay=json!({"schema":"ls16-replay-v1","scope":"PRIVATE historical responses; not live state or full firmware simulation","observations":observations});
    Ok((report,replay))
}
/// Select exact historic request + explicit observation ID; never invent responses.
/// Verifies replay record structure and response digest, not live device/authenticity.
pub fn replay_at(dataset:&Value,tx:&[u8],id:&str)->R<Vec<u8>>{
    require(dataset["schema"]=="ls16-replay-v1","wrong replay schema")?;
    require(frame(tx,0x70),"only valid GET frames")?;
    let matches:Vec<_>=arr(dataset,"observations")?.iter().filter(|v|v["id"].as_str()==Some(id)).collect();
    require(matches.len()==1,"unknown or ambiguous observation ID")?;
    let v=matches[0]; require(unhex(strv(v,"request_hex")?)?==tx,"request differs from recorded observation")?;
    let raw=unhex(strv(v,"response_hex")?)?;
    require(frame(&raw,0x80)&&raw[1]==tx[1]&&strv(v,"response_sha256")?.eq_ignore_ascii_case(&hash(&raw)),"invalid replay response")?;
    Ok(raw)
}
#[cfg(test)]
mod tests{
    use super::*;
    fn tx()->Vec<u8>{unhex("6f08700100008f").unwrap()}
    fn rx()->Vec<u8>{unhex("6f08800100448f").unwrap()}
    fn data()->Value{json!({"schema":"ls16-replay-v1","observations":[{"id":"x","request_hex":hex(&tx()),"response_hex":hex(&rx()),"response_sha256":hash(&rx())}]})}
    #[test]fn roundtrip(){assert_eq!(replay_at(&data(),&tx(),"x").unwrap(),rx());}
    #[test]fn wrong_request(){let mut t=tx();t[5]=1;assert!(replay_at(&data(),&t,"x").is_err());}
    #[test]fn no_write(){let mut t=tx();t[2]=0x71;assert!(replay_at(&data(),&t,"x").is_err());}
    #[test]fn unknown_observation(){assert!(replay_at(&data(),&tx(),"unknown").is_err());}
    #[test]fn tampered(){let mut d=data();d["observations"][0]["response_hex"]=json!("6f08800100458f");assert!(replay_at(&d,&tx(),"x").is_err());}
    #[test]fn duplicate(){let mut d=data();let v=d["observations"][0].clone();d["observations"].as_array_mut().unwrap().push(v);assert!(replay_at(&d,&tx(),"x").is_err());}
    #[test]fn frame_length(){assert!(!frame(&[0x6f,8,0x80,1,0,0x8f],0x80));assert!(frame(&[0x6f,8,0x80,0,0,0x8f],0x80));}
    #[test]fn unsafe_names(){for n in ["../a","..","a\\b","C:a","/a",""]{assert!(local_name(n).is_err());}}
    #[test]fn index_tamper_and_gap(){let b=rx();let mut i=json!({"binary_length":b.len(),"sha256":hash(&b),"entries":[{"offset":0,"size":b.len(),"sha256":hash(&b),"kind":"ble_notification","uuid":"u"}]});assert!(verify_index(&b,&i).is_ok());i["entries"][0]["offset"]=json!(1);assert!(verify_index(&b,&i).is_err());i["entries"][0]["offset"]=json!(0);i["entries"][0]["sha256"]=json!("wrong");assert!(verify_index(&b,&i).is_err());}
    #[test]fn invalid_hex(){assert!(unhex("0").is_err());assert!(unhex("é").is_err());assert!(unhex("zz").is_err());}
    #[test]fn match_ambiguity(){let rr=json!({"raw_hex":hex(&rx()),"bytes":rx().len()});let q=json!({"responses_since_command":[rr.clone(),rr],"responses_matching_opcode":2});assert!(match_response(&q,&tx()).is_err());}
    #[test]fn no_response_distinct_from_empty(){let q=json!({"responses_since_command":[],"responses_matching_opcode":0});assert!(match_response(&q,&tx()).unwrap().is_none());let r=json!({"raw_hex":"6f088000008f","bytes":6});let q=json!({"responses_since_command":[r],"responses_matching_opcode":1});assert_eq!(match_response(&q,&tx()).unwrap().unwrap().1.len(),6);}
}
