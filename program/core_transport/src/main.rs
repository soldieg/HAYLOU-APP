use ls16_core_transport::{Query,Datum,Provenance,VirtualTransport,ReplayTransport,ReadTransport};
use ls16_digital_twin::Twin;
use ls16_protocol_replay::unhex;
use serde_json::Value;
use std::{env,fs};
fn run()->Result<(),String>{
    let path=env::args().nth(1).ok_or("Usage: ls16-core-transport H003_REPLAY_PRIVATE.json")?;
    let data:Value=serde_json::from_slice(&fs::read(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let mut counts=[0usize;3];let mut parity=[0usize;3];let mut skipped=0usize;let mut failures=0usize;
    for o in data["observations"].as_array().ok_or("missing observations")?{
        let req=unhex(o["request_hex"].as_str().ok_or("missing request")?)?;
        let Some((i,q))=Query::ALL.iter().copied().enumerate().find(|(_,q)|q.request()==req)else{skipped+=1;continue;};
        counts[i]+=1;
        let mut replay=ReplayTransport::new(&data);replay.select(q,o["id"].as_str().ok_or("missing id")?);
        let r=replay.read(q).map_err(|e|format!("historical decoder rejected: {e:?}"))?;
        let mut twin=Twin::default();
        if let Datum::Percent(p)=r.value{
            if p==0{skipped+=1;continue;}
            twin.inject_battery(p).map_err(|e|format!("{e:?}"))?;
        }
        twin.connect().map_err(|e|format!("{e:?}"))?;
        let v=VirtualTransport{twin}.read(q).map_err(|e|format!("{e:?}"))?;
        if r.raw==v.raw&&r.value==v.value&&matches!(r.source,Provenance::Historical{..})&&v.source==Provenance::Synthetic{parity[i]+=1;}else{failures+=1;}
    }
    for (i,q) in Query::ALL.iter().enumerate(){println!("{q:?}: {} historical records; {} byte-identical synthetic scenarios",counts[i],parity[i]);}
    println!("Total parity: {}; mismatches: {}; unmodeled/zero-battery skipped: {}",parity.iter().sum::<usize>(),failures,skipped);
    if failures>0||parity.iter().sum::<usize>()==0{return Err("Parity gate failed".into());}
    Ok(())
}
fn main(){if let Err(e)=run(){eprintln!("ERROR: {e}");std::process::exit(1);}}
