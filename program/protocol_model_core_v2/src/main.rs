use ls16_protocol_model::{interpret,synthetic,Evidence,Data,Kind,DYNAMIC};
use ls16_protocol_replay::{unhex,replay_at};
use ls16_device_model::studio::Studio;
use serde_json::{Value,json};
use std::{collections::{BTreeMap,BTreeSet},env,fs,path::Path};
fn run()->Result<(),String>{
 let a:Vec<_>=env::args().collect();if a.len()!=3{return Err("usage: ls16-protocol-model REPLAY_JSON NEW_REPORT_JSON".into())}
 if Path::new(&a[2]).exists(){return Err("output exists".into())}
 let d:Value=serde_json::from_slice(&fs::read(&a[1]).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 let mut counts=BTreeMap::<String,usize>::new();let mut kinds=BTreeMap::<String,usize>::new();let mut typed_keys=BTreeSet::new();let mut dynamic_keys=BTreeSet::new();let mut parity=0;let mut mismatch=0;let mut errors=0;let mut total=0;
 for o in d["observations"].as_array().ok_or("no observations")?{
  total+=1;let tx=unhex(o["request_hex"].as_str().ok_or("request")?)?;let raw=replay_at(&d,&tx,o["id"].as_str().ok_or("id")?)?;
  let p=match interpret(&tx,&raw){Ok(p)=>p,Err(_)=>{errors+=1;continue}};
  *counts.entry(format!("{:?}",p.evidence)).or_default()+=1;
  if let Some(k)=p.kind{*kinds.entry(format!("{k:?}")).or_default()+=1;if matches!(p.evidence,Evidence::SdkAndCapture|Evidence::Partial){typed_keys.insert(o["request_hex"].as_str().unwrap().to_owned());}
   if DYNAMIC.contains(&k){
    let mut s=Studio::default();
    if let (Kind::Battery,Data::Number(n))=(k,&p.value){s.set_charge(*n as u8).map_err(|e|format!("{e:?}"))?;}
    let id=s.connect().map_err(|e|format!("{e:?}"))?;s.full_access(id,true,60).map_err(|e|format!("{e:?}"))?;
    let mut settings=s.settings().map_err(|e|format!("{e:?}"))?;
    match(k,&p.value){(Kind::Brightness,Data::Number(v))=>settings.brightness=*v as u8,(Kind::Duration,Data::Number(v))=>settings.display_secs=u8::try_from(*v).map_err(|e|e.to_string())?,(Kind::Units,Data::UnitMetric(v))=>settings.metric=*v,(Kind::TimeFormat,Data::Hour24(v))=>settings.hour24=*v,_=>{}}
    s.apply(id,settings,None).map_err(|e|format!("{e:?}"))?;
    if synthetic(&s,k).map_err(|e|format!("{e:?}"))?==raw{parity+=1;dynamic_keys.insert(o["request_hex"].as_str().unwrap().to_owned());}else{mismatch+=1;}
   }
  }
 }
 let report=json!({"scope":"Historical decoding and isolated synthetic parity; no new physical evidence. Counts include partial interpretation; no identity or raw health data exported.","total":total,"classification_counts":counts,"observations_by_kind":kinds,"distinct_typed_or_partial_gets":typed_keys.len(),"distinct_dynamic_gets":dynamic_keys.len(),"dynamic_parity":parity,"dynamic_mismatches":mismatch,"strict_rejections":errors});
 println!("{}",serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?);
 if mismatch!=0||errors!=0||dynamic_keys.len()!=DYNAMIC.len(){return Err("validation gate failed".into())}
 fs::write(&a[2],serde_json::to_vec_pretty(&report).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;Ok(())
}
fn main(){if let Err(e)=run(){eprintln!("ERROR: {e}");std::process::exit(1)}}
