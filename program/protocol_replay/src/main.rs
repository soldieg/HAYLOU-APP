use ls16_protocol_replay::{audit,replay_at,unhex};
use std::{env,fs,path::Path};
fn run()->Result<(),String>{
    let args:Vec<_>=env::args().collect();
    if args.len()!=3{return Err("Usage: ls16-protocol-replay PROJECT_ROOT NEW_OUTPUT_DIR".into());}
    let root=Path::new(&args[1]);let out=Path::new(&args[2]);
    if out.exists(){return Err("Output must be a new directory; refusing overwrite".into());}
    let (report,replay)=audit(root)?;
    let obs=replay["observations"].as_array().ok_or("missing observations")?;
    if obs.is_empty(){return Err("No verified historical observations".into());}
    for o in obs{let tx=unhex(o["request_hex"].as_str().ok_or("missing request")?)?;let rx=replay_at(&replay,&tx,o["id"].as_str().ok_or("missing ID")?)?;if rx!=unhex(o["response_hex"].as_str().ok_or("missing response")?)?{return Err("replay byte mismatch".into());}}
    fs::create_dir(out).map_err(|e|e.to_string())?;
    for (file,value) in [("H002_CATALOG.json",&report),("H003_REPLAY_PRIVATE.json",&replay)]{fs::write(out.join(file),serde_json::to_vec_pretty(value).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;}
    for k in ["unique_capture_json","duplicate_json","verified_full_index","requests_total","valid_get_frames","non_get_or_invalid","distinct_get_frames","distinct_get_frames_with_verified_response","verified_observations","verified_empty_frame_bodies","missing_matching_frame_in_indexed_captures","sdk_source_files","sdk_distinct_filenames","exclusions"]{println!("{k}: {}",report[k]);}
    println!("Exact historical response replay: {}/{} passed. OFFLINE ONLY.",obs.len(),obs.len());Ok(())
}
fn main(){if let Err(e)=run(){eprintln!("ERROR: {e}");std::process::exit(1);}}
