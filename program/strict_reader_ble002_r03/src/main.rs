//! One-shot read-only physical adapter. No auto-start, re-pair, SET, OTA or reconnect.
use btleplug::api::{
    Central, CharPropFlags, Characteristic, Manager as _, Peripheral as _, ScanFilter,
    ValueNotification, WriteType,
};
use btleplug::platform::{Manager, Peripheral};
use chrono::Utc;
use futures::{Stream, StreamExt};
use ls16_protocol_model::Kind;
use ls16_strict_reader::{
    archive, exact_target, record, request, run_owned_session, seal, select, target_valid, verify,
    PLAN, target,
};
use serde_json::Value;
use std::{
    fs::{self, File, OpenOptions},
    future::Future,
    io::{Read, Write},
    path::Path,
    pin::Pin,
    time::Duration,
};
use tokio::time::{sleep, timeout, timeout_at, Instant};
use uuid::Uuid;
const SERVICE: Uuid = Uuid::from_u128(0x0000600600001000800000805f9b34fb);
const TX: Uuid = Uuid::from_u128(0x0000800100001000800000805f9b34fb);
const ACK: Uuid = Uuid::from_u128(0x0000800200001000800000805f9b34fb);
const MAX_NOTIFICATIONS: usize = 128;
type Notifications = Pin<Box<dyn Stream<Item = ValueNotification> + Send>>;
type R<T> = Result<T, String>;
async fn bounded<T, E: std::fmt::Display>(
    label: &str,
    secs: u64,
    f: impl Future<Output = Result<T, E>>,
) -> R<T> {
    timeout(Duration::from_secs(secs), f)
        .await
        .map_err(|_| format!("{label}: timeout"))?
        .map_err(|e| format!("{label}: operation failed: {e}"))
}
#[cfg(windows)]
fn lock() -> R<File> {
    use std::os::windows::fs::OpenOptionsExt;
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .share_mode(0)
        .open(std::env::temp_dir().join("haylou-ls16-collector.lock"))
        .map_err(|_| "exclusive collector lock unavailable".into())
}
#[cfg(not(windows))]
fn lock() -> R<File> {
    Err("Windows-only adapter".into())
}
async fn scan() -> R<Peripheral> {
    if !target_valid(&target()) {
        return Err("invalid configured target".into());
    }
    let manager = bounded("BLE manager", 8, Manager::new()).await?;
    let adapters = bounded("adapters", 8, manager.adapters()).await?;
    if adapters.is_empty() || adapters.len() > 4 {
        return Err("no adapter or too many adapters; manual review".into());
    }
    let mut found = Vec::new();
    for a in adapters {
        bounded("start scan", 8, a.start_scan(ScanFilter::default())).await?;
        sleep(Duration::from_secs(6)).await;
        let observed = bounded("scan inventory", 8, a.peripherals()).await;
        let stop = bounded("stop scan", 8, a.stop_scan()).await;
        stop?;
        for p in observed? {
            if exact_target(&p.address().to_string()) {
                let props=bounded("advertisement properties",5,p.properties()).await?;
                let name=props.and_then(|x|x.local_name).unwrap_or_default().to_ascii_uppercase();
                if !["HAYLOU SOLAR PLUS","HAYLOU SOLAR PLUS RT3","HAYLOU RT3","HAYLOU LS16","LS16","LS16002"].contains(&name.as_str()){return Err("LS16 advertisement not confirmed".into())}
                found.push(p);
            }
        }
    }
    if found.len() != 1 {
        return Err(format!(
            "configured target not uniquely located ({} matches)",
            found.len()
        ));
    }
    Ok(found.remove(0))
}
fn characteristic(
    chars: &std::collections::BTreeSet<Characteristic>,
    id: Uuid,
) -> R<Characteristic> {
    let mut found = chars
        .iter()
        .filter(|c| c.uuid == id && c.service_uuid == SERVICE);
    let c = found
        .next()
        .ok_or("expected vendor characteristic absent")?;
    if found.next().is_some() {
        return Err("ambiguous vendor characteristic".into());
    }
    Ok(c.clone())
}
async fn flush(stream: &mut Notifications) -> R<()> {
    for _ in 0..MAX_NOTIFICATIONS {
        match timeout(Duration::from_millis(80), stream.next()).await {
            Err(_) => return Ok(()),
            Ok(None) => return Err("notification stream ended".into()),
            Ok(Some(_)) => {}
        }
    }
    Err("notification queue not quiet".into())
}
async fn get(
    p: &Peripheral,
    tx: &Characteristic,
    ack: &Characteristic,
    stream: &mut Notifications,
    k: Kind,
) -> R<Value> {
    if !exact_target(&p.address().to_string())
        || !bounded("link status", 5, p.is_connected()).await?
    {
        return Err("target/link changed".into());
    }
    flush(stream).await?;
    let bytes = request(k)?;
    bounded(
        "GET write",
        5,
        p.write(tx, &bytes, WriteType::WithoutResponse),
    )
    .await?;
    sleep(Duration::from_millis(200)).await;
    bounded(
        "transport ACK",
        5,
        p.write(ack, &[3], WriteType::WithoutResponse),
    )
    .await?;
    let deadline = Instant::now() + Duration::from_millis(3800);
    let mut responses = Vec::new();
    let mut stamps = Vec::new();
    let mut count = 0;
    loop {
        match timeout_at(deadline, stream.next()).await {
            Err(_) => break,
            Ok(None) => return Err("notification stream ended".into()),
            Ok(Some(n)) => {
                count += 1;
                if count > MAX_NOTIFICATIONS || n.value.len() > 4096 {
                    return Err("response window exceeded limits".into());
                }
                // Discard unsolicited/unrelated data; only retain candidate frames for this GET.
                if n.uuid == ACK
                    && n.value.len() >= 2
                    && n.value[0] == 0x6f
                    && n.value[1] == bytes[1]
                {
                    responses.push(n.value);
                    stamps.push(Utc::now().to_rfc3339());
                }
            }
        }
        if Instant::now() >= deadline {
            break;
        }
    }
    let rx = select(k, &responses)?;
    if stamps.len() != 1 {
        return Err("ambiguous candidate time".into());
    }
    record(k, &rx, &stamps[0])
}
async fn reads(p: &Peripheral) -> R<Vec<Value>> {
    bounded("discover services", 12, p.discover_services()).await?;
    let chars = p.characteristics();
    let tx = characteristic(&chars, TX)?;
    let ack = characteristic(&chars, ACK)?;
    if !tx
        .properties
        .contains(CharPropFlags::WRITE_WITHOUT_RESPONSE)
        || !ack
            .properties
            .contains(CharPropFlags::WRITE_WITHOUT_RESPONSE)
        || !ack
            .properties
            .intersects(CharPropFlags::NOTIFY | CharPropFlags::INDICATE)
    {
        return Err("expected GATT capabilities absent".into());
    }
    let mut stream = bounded("notifications", 5, p.notifications()).await?;
    bounded("subscribe ACK", 8, p.subscribe(&ack)).await?;
    let result = async {
        let mut rows = Vec::new();
        for k in PLAN {
            let row = get(p, &tx, &ack, &mut stream, k).await?;
            println!("GET {k:?}: validated candidate");
            rows.push(row);
        }
        Ok(rows)
    }
    .await;
    drop(stream);
    let unsubscribe = bounded("unsubscribe ACK", 5, p.unsubscribe(&ack)).await;
    ls16_strict_reader::finish_read_cleanup(result, unsubscribe)
}
async fn read_once(output: &Path) -> R<()> {
    let _guard = lock()?;
    fs::create_dir(output).map_err(|_| "output must be a new writable directory")?;
    let result=async{
  let p=scan().await?;
  if !exact_target(&p.address().to_string()){return Err("target mismatch".into())}
  if bounded("existing link",5,p.is_connected()).await?{return Err("existing connection; refusing to reuse or disconnect it".into())}
  let start=Utc::now().to_rfc3339();
  let rows=run_owned_session(
   ||bounded("connect",15,p.connect()),
   ||async{reads(&p).await},
   ||async{
    let disconnected=bounded("disconnect",10,p.disconnect()).await;
    let state=bounded("post-disconnect status",5,p.is_connected()).await;
    match(disconnected,state){
     (Ok(()),Ok(false))=>Ok(()),
     (close,status)=>Err(format!("disconnect not confirmed; disconnect={close:?}; post-disconnect status={status:?}")),
    }
   }
  ).await?;
  let evidence=seal(rows,&start,&Utc::now().to_rfc3339())?;
  let bytes=serde_json::to_vec_pretty(&evidence).map_err(|e|e.to_string())?;
  let pending=output.join("capture.pending");
  let mut f=OpenOptions::new().write(true).create_new(true).open(&pending).map_err(|e|e.to_string())?;
  f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;drop(f);
  fs::rename(&pending,output.join("capture.json")).map_err(|e|e.to_string())?;
  println!("STRICT_READ_COMPLETE: model, firmware, battery; disconnected; local evidence saved.");
  Ok(())
 }.await;
    if let Err(e) = &result {
        let _ = fs::write(
            output.join("FAILURE.txt"),
            format!("No successful session published. {e}\n"),
        );
    }
    result
}
fn verify_archive(path: &Path) -> R<()> {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("invalid final filename")?;
    let parent = path.parent().ok_or("missing parent")?;
    let rows = archive::verify_session(parent, stem, &target())?;
    for (i, r) in rows.iter().enumerate() {
        println!(
            "ARCHIVE {}: index={} GET={} entries={} bytes={}",
            if i + 1 == rows.len() {
                "FINAL"
            } else {
                "INTERMEDIATE"
            },
            r.index,
            r.requests,
            r.entries,
            r.bytes
        );
    }
    println!("ARCHIVE_COMPLETE: {} records, {} GET, {} index entries, {} bytes; historical integrity only",rows.len(),rows.iter().map(|r|r.requests).sum::<usize>(),rows.iter().map(|r|r.entries).sum::<usize>(),rows.iter().map(|r|r.bytes).sum::<usize>());
    Ok(())
}
fn verify_evidence(path: &Path) -> R<()> {
    let f = File::open(path).map_err(|e| e.to_string())?;
    let mut b = Vec::new();
    f.take(65537)
        .read_to_end(&mut b)
        .map_err(|e| e.to_string())?;
    if b.len() > 65536 {
        return Err("evidence too large".into());
    }
    let v: Value = serde_json::from_slice(&b).map_err(|e| e.to_string())?;
    verify(&v)?;
    println!("EVIDENCE_VERIFIED: structure and digests; not independent device authentication");
    Ok(())
}
#[tokio::main]
async fn main() {
    let a: Vec<_> = std::env::args().skip(1).collect();
    let result=match a.as_slice(){
  [f] if f=="--preflight-local"=>lock().and_then(|_guard|if target_valid(&target())&&PLAN.iter().all(|k|request(*k).is_ok()){println!("LOCAL_PREFLIGHT_OK: exact target + exclusive local lock + 3 GET frames; no BLE operation");Ok(())}else{Err("invalid build target or plan".into())}),
  [f] if f=="--scan-only"=>async{let _guard=lock()?;let p=scan().await?;let state=bounded("existing link",5,p.is_connected()).await?;println!("EXACT_TARGET_LOCATED: existing local GATT connection={state}; no connection initiated");Ok(())}.await,
  [f,confirm,p] if f=="--read-once"&&confirm=="--confirm-owned-exclusive"=>read_once(Path::new(p)).await,
  [f,p] if f=="--verify-archive"=>verify_archive(Path::new(p)),
  [f,p] if f=="--verify-evidence"=>verify_evidence(Path::new(p)),
  _=>Err("Usage: --preflight-local | --scan-only | --read-once --confirm-owned-exclusive NEW_DIR | --verify-archive FINAL_JSON | --verify-evidence CAPTURE_JSON".into())
 };
    if let Err(e) = result {
        eprintln!("ERROR: {e}");
        std::process::exit(1)
    }
}
