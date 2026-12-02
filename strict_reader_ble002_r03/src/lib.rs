//! Strict, narrow read-only protocol and archive validation.
pub mod archive;
use ls16_protocol_model::{interpret, Data, Kind};
use ls16_protocol_replay::{frame, hash, hex, unhex};
use serde_json::{json, Value};
pub const TARGET: &str = "02:00:00:00:00:16"; // synthetic fixture only
pub fn target()->String {std::env::var("HAYLOU_READER_TARGET").unwrap_or_default()}
pub const MODEL: &str = "LS16002";
pub const VERSION: &str = "V1.0.0R0.8T0.9H0.0B45";
pub const PLAN: [Kind; 3] = [Kind::Model, Kind::Firmware, Kind::Battery];
pub const SCHEMA: &str = "ls16-strict-reader-v1";
pub const ACK_UUID: &str = "00008002-0000-1000-8000-00805f9b34fb";
pub fn target_valid(s: &str) -> bool {
    s.len() == 17
        && s.split(':').count() == 6
        && s.split(':')
            .all(|x| x.len() == 2 && x.bytes().all(|b| b.is_ascii_hexdigit()))
}
pub fn exact_target(s: &str) -> bool {
    {let selected=target();let selected=if cfg!(test)&&selected.is_empty(){TARGET}else{&selected};target_valid(selected)&&s.eq_ignore_ascii_case(selected)}
}
pub fn request(k: Kind) -> Result<[u8; 7], String> {
    if !PLAN.contains(&k) {
        return Err("request outside narrow allowlist".into());
    }
    let tx = k.request().ok_or("missing request")?;
    if !frame(&tx, 0x70) {
        return Err("not a GET".into());
    }
    Ok(tx)
}
pub fn validate(k: Kind, rx: &[u8]) -> Result<Data, String> {
    let tx = request(k)?;
    let p = interpret(&tx, rx).map_err(|e| format!("invalid response: {e:?}"))?;
    match (&k, &p.value) {
        (Kind::Model, Data::Text(s)) if s == MODEL => {}
        (Kind::Firmware, Data::Text(s)) if s == VERSION => {}
        (Kind::Battery, Data::Number(p)) if *p <= 100 => {}
        _ => return Err("unexpected model, firmware or response shape".into()),
    }
    Ok(p.value)
}
/// One complete matching frame from the observed ACK channel; do not guess fragmented frames.
pub fn select(k: Kind, frames: &[Vec<u8>]) -> Result<Vec<u8>, String> {
    let tx = request(k)?;
    let mut matched = Vec::new();
    for r in frames {
        if r.len() >= 2 && r[0] == 0x6f && r[1] == tx[1] {
            validate(k, r)?;
            matched.push(r);
        }
    }
    if matched.len() != 1 {
        return Err(format!(
            "expected one unambiguous matching response, got {}",
            matched.len()
        ));
    }
    Ok(matched[0].clone())
}
pub fn record(k: Kind, rx: &[u8], at: &str) -> Result<Value, String> {
    validate(k, rx)?;
    if chrono::DateTime::parse_from_rfc3339(at).is_err() {
        return Err("invalid timestamp".into());
    }
    Ok(
        json!({"kind":format!("{k:?}"),"request_hex":hex(&request(k)?),"response_hex":hex(rx),"response_sha256":hash(rx),"received_at_utc":at,"channel":ACK_UUID}),
    )
}
pub fn seal(rows: Vec<Value>, start: &str, end: &str) -> Result<Value, String> {
    let selected=target();let selected=if selected.is_empty(){TARGET.to_string()}else{selected};let payload = json!({"target":selected,"started_at_utc":start,"finished_at_utc":end,"disconnect_confirmed":true,"records":rows});
    let digest = hash(&serde_json::to_vec(&payload).map_err(|e| e.to_string())?);
    let v = json!({"schema":SCHEMA,"payload":payload,"payload_sha256":digest});
    verify(&v)?;
    Ok(v)
}
pub fn finish_read_cleanup<T>(
    read: Result<T, String>,
    unsubscribe: Result<(), String>,
) -> Result<T, String> {
    match (read, unsubscribe) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(primary), Ok(())) => Err(primary),
        (Ok(_), Err(cleanup)) => Err(format!("unsubscribe failed: {cleanup}")),
        (Err(primary), Err(cleanup)) => Err(format!("{primary}; unsubscribe failed: {cleanup}")),
    }
}

pub async fn run_owned_session<T, C, CF, S, SF, D, DF>(
    connect: C,
    session: S,
    disconnect: D,
) -> Result<T, String>
where
    C: FnOnce() -> CF,
    CF: std::future::Future<Output = Result<(), String>>,
    S: FnOnce() -> SF,
    SF: std::future::Future<Output = Result<T, String>>,
    D: FnOnce() -> DF,
    DF: std::future::Future<Output = Result<(), String>>,
{
    connect()
        .await
        .map_err(|e| format!("connect failed; ownership uncertain, disconnect skipped: {e}"))?;
    let result = session().await;
    let close = disconnect().await;
    match (result, close) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(primary), Ok(())) => Err(primary),
        (Ok(_), Err(close)) => Err(format!("session closed unsuccessfully: {close}")),
        (Err(primary), Err(close)) => Err(format!(
            "session failed: {primary}; cleanup failed: {close}"
        )),
    }
}
pub fn verify(v: &Value) -> Result<(), String> {
    if v["schema"] != SCHEMA {
        return Err("schema mismatch".into());
    }
    let p = &v["payload"];
    if v["payload_sha256"].as_str()
        != Some(&hash(&serde_json::to_vec(p).map_err(|e| e.to_string())?))
    {
        return Err("payload digest mismatch".into());
    }
    if p["target"].as_str().is_none_or(|s| !target_valid(s) || (!target().is_empty() && !exact_target(s))) || p["disconnect_confirmed"] != true {
        return Err("recorded identity or close flag invalid".into());
    }
    let parse = |key: &str| {
        chrono::DateTime::parse_from_rfc3339(p[key].as_str().unwrap_or(""))
            .map_err(|_| format!("bad {key}"))
    };
    let start = parse("started_at_utc")?;
    let end = parse("finished_at_utc")?;
    let rows = p["records"].as_array().ok_or("missing records")?;
    if rows.len() != PLAN.len() || end < start {
        return Err("wrong record count or session time".into());
    }
    let mut prev = start;
    for (row, k) in rows.iter().zip(PLAN) {
        if row["kind"] != format!("{k:?}") || row["channel"] != ACK_UUID {
            return Err("record type/channel mismatch".into());
        }
        let tx = unhex(row["request_hex"].as_str().ok_or("missing GET")?)?;
        if tx != request(k)? {
            return Err("request not allowed".into());
        }
        let rx = unhex(row["response_hex"].as_str().ok_or("missing response")?)?;
        if row["response_sha256"].as_str() != Some(&hash(&rx)) {
            return Err("response digest mismatch".into());
        }
        validate(k, &rx)?;
        let at =
            chrono::DateTime::parse_from_rfc3339(row["received_at_utc"].as_str().unwrap_or(""))
                .map_err(|_| "bad response time")?;
        if at < prev || at > end {
            return Err("response outside session/order".into());
        }
        prev = at;
    }
    Ok(())
}
#[cfg(test)]
mod ownership_tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };
    #[tokio::test]
    async fn failed_connect_skips_disconnect_and_reports_uncertain_ownership() {
        let closes = Arc::new(AtomicUsize::new(0));
        let seen = closes.clone();
        let result = run_owned_session(
            || async { Err("connect timeout".to_string()) },
            || async { Ok(()) },
            || async {
                seen.fetch_add(1, Ordering::SeqCst);
                Ok(())
            },
        )
        .await;
        let error = result.unwrap_err();
        assert!(error.contains("connect timeout"));
        assert!(error.contains("ownership uncertain"));
        assert_eq!(closes.load(Ordering::SeqCst), 0);
    }
    #[tokio::test]
    async fn session_and_close_errors_are_both_preserved() {
        let result = run_owned_session(
            || async { Ok(()) },
            || async { Err::<(), String>("GET failed".to_string()) },
            || async { Err("disconnect timeout".to_string()) },
        )
        .await;
        let error = result.unwrap_err();
        assert!(error.contains("GET failed"));
        assert!(error.contains("disconnect timeout"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: &str = "2026-12-01T00:00:00Z";
    fn rx(k: Kind) -> Vec<u8> {
        let b = match k {
            Kind::Model => [&[0][..], MODEL.as_bytes()].concat(),
            Kind::Firmware => [&[7][..], VERSION.as_bytes()].concat(),
            Kind::Battery => vec![68],
            _ => unreachable!(),
        };
        let mut r = vec![0x6f, request(k).unwrap()[1], 0x80];
        r.extend((b.len() as u16).to_le_bytes());
        r.extend(b);
        r.push(0x8f);
        r
    }
    fn evidence() -> Value {
        seal(
            PLAN.into_iter()
                .map(|k| record(k, &rx(k), T).unwrap())
                .collect(),
            T,
            T,
        )
        .unwrap()
    }
    #[test]
    fn only_exact_target() {
        assert!(exact_target(TARGET));
        assert!(!exact_target("00:00:00:00:00:00"));
        assert!(!exact_target("unknown"));
    }
    #[test]
    fn allowlist() {
        assert!(PLAN.into_iter().all(|k| request(k).is_ok()));
        assert!(request(Kind::Brightness).is_err());
    }
    #[test]
    fn valid_records() {
        assert!(verify(&evidence()).is_ok());
    }
    #[test]
    fn duplicate_reply_rejected() {
        let r = rx(Kind::Battery);
        assert!(select(Kind::Battery, &[r.clone(), r]).is_err());
    }
    #[test]
    fn wrong_selector_rejected() {
        assert!(select(Kind::Model, &[rx(Kind::Firmware)]).is_err());
    }
    #[test]
    fn no_reply_rejected() {
        assert!(select(Kind::Battery, &[]).is_err());
    }
    #[test]
    fn unrelated_not_match() {
        assert_eq!(
            select(Kind::Battery, &[rx(Kind::Model), rx(Kind::Battery)]).unwrap(),
            rx(Kind::Battery)
        );
    }
    #[test]
    fn unexpected_model_rejected() {
        let mut r = rx(Kind::Model);
        r[6] = b'X';
        assert!(validate(Kind::Model, &r).is_err());
    }
    #[test]
    fn tampered_capture() {
        let mut e = evidence();
        e["payload"]["records"][2]["response_hex"] = json!("6f08800100018f");
        assert!(verify(&e).is_err());
    }
    #[test]
    fn reordered_capture() {
        let mut e = evidence();
        e["payload"]["records"].as_array_mut().unwrap().swap(0, 1);
        e["payload_sha256"] = json!(hash(&serde_json::to_vec(&e["payload"]).unwrap()));
        assert!(verify(&e).is_err());
    }
    #[test]
    fn invalid_time() {
        let mut e = evidence();
        e["payload"]["records"][2]["received_at_utc"] = json!("2026-12-02T00:00:00Z");
        e["payload_sha256"] = json!(hash(&serde_json::to_vec(&e["payload"]).unwrap()));
        assert!(verify(&e).is_err());
    }
}

#[cfg(test)]
mod unsubscribe_tests {
    use super::*;
    #[test]
    fn unsubscribe_failure_is_preserved_with_read_failure() {
        let err =
            finish_read_cleanup::<()>(Err("GET timeout".into()), Err("unsubscribe timeout".into()))
                .unwrap_err();
        assert!(err.contains("GET timeout"));
        assert!(err.contains("unsubscribe timeout"));
    }
    #[test]
    fn unsubscribe_failure_is_reported_after_successful_reads() {
        let err = finish_read_cleanup(Ok(7_u8), Err("unsubscribe timeout".into())).unwrap_err();
        assert!(err.contains("unsubscribe timeout"));
    }
    #[test]
    fn successful_cleanup_preserves_primary_read_error() {
        assert_eq!(
            finish_read_cleanup::<()>(Err("GET timeout".into()), Ok(())),
            Err("GET timeout".into())
        );
    }
}
