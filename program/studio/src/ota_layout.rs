//! Verified offline structure readers, not flash/OTA writers.
use serde_json::{json,Value};
use std::{fs,path::Path};
const LS05_HEADER:usize=512;
const RTL_HEADER:usize=1024;
const COMPARE:&str=include_str!("../evidence/STRUCTURAL_ANALYSIS_R02.json");
const DIAG:&str=include_str!("../evidence/LS11_COMPRESSION_DIAGNOSTICS_R02.json");
fn le16(b:&[u8],i:usize)->Result<u16,String>{let s=b.get(i..i+2).ok_or("truncated u16")?;Ok(u16::from_le_bytes(s.try_into().unwrap()))}
fn le32(b:&[u8],i:usize)->Result<u32,String>{let s=b.get(i..i+4).ok_or("truncated u32")?;Ok(u32::from_le_bytes(s.try_into().unwrap()))}
fn tag<'a>(tags:&[(u8,&'a [u8])],id:u8,len:usize)->Result<&'a [u8],String>{
 let mut vals=tags.iter().filter(|x|x.0==id);let v=vals.next().ok_or(format!("missing TLV {id:02x}"))?.1;
 if vals.next().is_some()||v.len()!=len{return Err(format!("invalid TLV {id:02x}"))}Ok(v)
}
pub fn ls05(b:&[u8])->Result<Value,String>{
 if b.len()<LS05_HEADER+RTL_HEADER+8{return Err("short LS05 image".into())}
 let mut pos=0;let mut tags=Vec::new();
 while pos+3<=LS05_HEADER{
  let id=b[pos];if id==0{break}
  let n=u16::from_be_bytes([b[pos+1],b[pos+2]]) as usize;
  if n==0||pos+3+n>LS05_HEADER{return Err("invalid TLV length".into())}
  tags.push((id,&b[pos+3..pos+3+n]));pos+=3+n;
 }
 let chip=tag(&tags,3,32)?;if !chip.starts_with(b"RTL8762C\0"){return Err("unexpected chip marker".into())}
 let len=le32(tag(&tags,4,4)?,0)? as usize;
 let ver=le32(tag(&tags,2,4)?,0)?;
 let id=le16(tag(&tags,0x12,2)?,0)?;
 let flash=le32(tag(&tags,0x13,4)?,0)?;
 if len!=b.len()-LS05_HEADER||le32(tag(&tags,0x14,4)?,0)? as usize!=len||le32(tag(&tags,0x16,4)?,0)?!=ver{return Err("TLV consistency check failed".into())}
 let h=&b[LS05_HEADER..LS05_HEADER+RTL_HEADER];
 let flags=le16(h,2)?;let header_id=le16(h,4)?;let payload=le32(h,8)? as usize;
 let exe=le32(h,28)?;let load=le32(h,32)?;
 if h[0]!=5||header_id!=0x2793||id!=header_id||payload!=b.len()-LS05_HEADER-RTL_HEADER||flash.checked_add(1024)!=Some(exe)||load!=exe{return Err("Realtek layout consistency check failed".into())}
 let start=LS05_HEADER+RTL_HEADER;
 if b.get(start..start+4)!=Some(&[0x00,0x48,0x00,0x47]){return Err("unexpected entry trampoline".into())}
 let raw_entry=le32(b,start+4)?;let entry=raw_entry&!1;
 if raw_entry&1==0||entry<exe||entry-exe>=payload as u32{return Err("entry outside Thumb payload".into())}
 Ok(json!({"family":"Realtek RTL8762C","wrapper_bytes":512,"header_bytes":1024,"payload_offset":start,"payload_bytes":payload,
  "tlv_count":tags.len(),"tlv_end":pos,"version_field":ver,"version_candidate":format!("V{:06}",ver>>12),
  "image_id":format!("0x{header_id:04X}"),"flags":format!("0x{flags:04X}"),"xip_flag":flags&1!=0,"encrypted_payload_flag":flags&2!=0,
  "flash_address":format!("0x{flash:08X}"),"execution_base":format!("0x{exe:08X}"),"load_base":format!("0x{load:08X}"),
  "thumb_entry_candidate":format!("0x{entry:08X}"),"layout_verified":true}))
}
pub fn ls11(b:&[u8])->Result<Value,String>{
 if b.len()<50||b[32..36]!=[0;4]{return Err("unexpected HCPU prefix".into())}
 let orig=le32(b,36)?;let chunk=le32(b,40)?;let first=le32(b,44)?;
 if orig==0||orig>16*1024*1024||chunk!=10240||first<2||first as usize>b.len()-48{return Err("invalid compression header".into())}
 if b[48..50]!=[0x78,0xda]{return Err("unexpected zlib header".into())}
 Ok(json!({"family":"SiFli OTA format (APK and SDK evidence)","component":"HCPU","compressed_file_bytes":b.len(),"original_length_field":orig,
  "chunk_length_field":chunk,"expected_chunks_if_standard":orig.div_ceil(chunk),"first_compressed_length_field":first,
  "stream_offset":48,"zlib_header":"78 DA","layout_candidate":true,"decompression_verified":false}))
}
fn same(a:&Value,b:&Value,k:&str)->bool{
 let x=a["components"][k]["sha256"].as_str();x.is_some()&&x==b["components"][k]["sha256"].as_str()
}
pub fn audit(root:&Path)->Result<Value,String>{
 let a=fs::read(root.join("LS05/V001947.bin")).map_err(|e|e.to_string())?;
 let b=fs::read(root.join("LS11/outcom_app.bin")).map_err(|e|e.to_string())?;
 let left=ls05(&a)?;let right=ls11(&b)?;
 let hist:Value=serde_json::from_str(COMPARE).map_err(|e|e.to_string())?;
 let rows=hist["ls11"].as_array().ok_or("comparison missing")?;
 if rows.len()!=4{return Err("comparison version count changed".into())}
 let diag:Value=serde_json::from_str(DIAG).map_err(|e|e.to_string())?;
 let font_all=rows.iter().all(|x|same(x,&rows[0],"outfont.bin"));
 let res_414_421=same(&rows[2],&rows[3],"outres.bin");
 let code_414_421=same(&rows[2],&rows[3],"outcom_app.bin");
 Ok(json!({"ls05":left,"ls11":right,"historical_comparison":{"versions":4,"font_identical_all":font_all,"resources_identical_414_421":res_414_421,"application_identical_414_421":code_414_421},
 "ls11_zlib_diagnostics":diag,"ghidra":{"source":"Ghidra 12.1.3; raw ARM Cortex import","function_candidates":829,"function_count_is_not_complete_semantic_mapping":true},
 "sources":["https://www.realmcu.com/img/ipd/en_638290111802009694.pdf","https://docs.sifli.com/projects/sdk/latest/en/sf32lb58x/middleware/dfu_service/firmware_generation.html","https://docs.sifli.com/projects/sdk/latest/sf32lb55x/example/ble/peripheral_with_ota/README.html"],
 "mode":"read_only_offline","physical_support":"unverified"}))
}
#[cfg(test)]mod tests{
 use super::*;
 fn root()->std::path::PathBuf{Path::new(env!("CARGO_MANIFEST_DIR")).join("firmware_samples")}
 #[test]#[ignore = "requires locally acquired firmware samples; see README"]fn real_ls05_layout(){let b=fs::read(root().join("LS05/V001947.bin")).unwrap();let r=ls05(&b).unwrap();assert_eq!(r["payload_bytes"],301248);assert_eq!(r["execution_base"],"0x0080E400");assert_eq!(r["thumb_entry_candidate"],"0x0080E578");assert_eq!(r["version_candidate"],"V001947");assert_eq!(r["encrypted_payload_flag"],false)}
 #[test]#[ignore = "requires locally acquired firmware samples; see README"]fn reject_ls05_truncation(){let b=fs::read(root().join("LS05/V001947.bin")).unwrap();assert!(ls05(&b[..b.len()-1]).is_err());assert!(ls05(&b[..511]).is_err())}
 #[test]#[ignore = "requires locally acquired firmware samples; see README"]fn reject_bad_tlv(){let mut b=fs::read(root().join("LS05/V001947.bin")).unwrap();b[1]=255;assert!(ls05(&b).is_err())}
 #[test]#[ignore = "requires locally acquired firmware samples; see README"]fn reject_outside_entry(){let mut b=fs::read(root().join("LS05/V001947.bin")).unwrap();b[1540..1544].copy_from_slice(&1u32.to_le_bytes());assert!(ls05(&b).is_err())}
 #[test]#[ignore = "requires locally acquired firmware samples; see README"]fn real_ls11_header(){let b=fs::read(root().join("LS11/outcom_app.bin")).unwrap();let r=ls11(&b).unwrap();assert_eq!(r["original_length_field"],2112528);assert_eq!(r["expected_chunks_if_standard"],207);assert_eq!(r["decompression_verified"],false)}
 #[test]#[ignore = "requires locally acquired firmware samples; see README"]fn reject_ls11_truncated(){let b=fs::read(root().join("LS11/outcom_app.bin")).unwrap();assert!(ls11(&b[..100]).is_err())}
 #[test]#[ignore = "requires locally acquired firmware samples; see README"]fn compare_resources(){let r=audit(&root()).unwrap();assert_eq!(r["historical_comparison"]["font_identical_all"],true);assert_eq!(r["historical_comparison"]["resources_identical_414_421"],true);assert_eq!(r["historical_comparison"]["application_identical_414_421"],false)}
}
