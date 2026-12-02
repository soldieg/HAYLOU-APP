//! Offline validation of committed intermediate monitor segments.
//! Expected identity and session must come from trusted local configuration;
//! agreement of JSON fields is not live authentication or freshness proof.
use ls16_protocol_replay::{frame, hash, unhex};
use serde_json::Value;
use std::{
    fs::{self, File},
    io::Read,
    path::Path,
};
const JSON_LIMIT: usize = 16 * 1024 * 1024;
const BIN_LIMIT: usize = 4 * 1024 * 1024;
const MAX_ENTRIES: usize = 8192;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub index: u64,
    pub requests: usize,
    pub entries: usize,
    pub bytes: usize,
}
fn check(ok: bool, s: &str) -> Result<(), String> {
    if ok {
        Ok(())
    } else {
        Err(s.into())
    }
}
fn string<'a>(j: &'a Value, k: &str) -> Result<&'a str, String> {
    j[k].as_str().ok_or_else(|| format!("missing {k}"))
}
fn num(j: &Value, k: &str) -> Result<usize, String> {
    j[k].as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| format!("invalid {k}"))
}
fn array<'a>(j: &'a Value, k: &str) -> Result<&'a [Value], String> {
    j[k].as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("invalid {k}"))
}
fn safe_stem(s: &str) -> bool {
    !s.is_empty() && s.len() <= 128 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn bounded(root: &Path, name: &str, cap: usize) -> Result<Vec<u8>, String> {
    let p = root.join(name);
    let resolved = fs::canonicalize(&p).map_err(|e| e.to_string())?;
    check(
        resolved.parent() == Some(root) && resolved.file_name() == p.file_name(),
        "file escapes capture root",
    )?;
    let f = File::open(resolved).map_err(|e| e.to_string())?;
    let mut b = Vec::new();
    f.take((cap + 1) as u64)
        .read_to_end(&mut b)
        .map_err(|e| e.to_string())?;
    check(b.len() <= cap, "file too large")?;
    Ok(b)
}
fn json(b: &[u8]) -> Result<Value, String> {
    serde_json::from_slice(b.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(b))
        .map_err(|e| e.to_string())
}
fn complete(j: &Value) -> bool {
    j["capture_incomplete"].is_null() || j["capture_incomplete"] == false
}
pub fn verify(root: &Path, session: &str, address: &str, index: u64) -> Result<Segment, String> {
    verify_record(root, session, address, index, false)
}
fn verify_record(
    root: &Path,
    session: &str,
    address: &str,
    index: u64,
    final_record: bool,
) -> Result<Segment, String> {
    check(
        safe_stem(session) && !address.is_empty(),
        "expected session/identity missing or invalid",
    )?;
    let root = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let stem = if final_record {
        session.to_owned()
    } else {
        format!("{session}_SEG{index:06}")
    };
    let j = json(&bounded(&root, &format!("{stem}.json"), JSON_LIMIT)?)?;
    check(
        j["monitor_session_id"] == session && j["monitor_segment_index"].as_u64() == Some(index),
        "session or segment mismatch",
    )?;
    if final_record {
        check(
            matches!(
                j["status"].as_str(),
                Some("version_read" | "gatt_read_no_version")
            ) && j["monitor_segment_final"] == true
                && j["monitor_segments_committed"].as_u64() == Some(index)
                && j["connected"] == true,
            "not a successful final record",
        )?;
        check(
            j["monitor_disconnected"] != true
                && j["monitor_transport_error"] != true
                && j["connection_lost_reason"].is_null()
                && j["error"].is_null(),
            "interrupted or failed final record",
        )?;
    } else {
        check(
            j["status"] == "monitor_segment"
                && j["monitor_segment_final"] == false
                && j["connected"] == true,
            "not a committed intermediate segment",
        )?;
    }
    check(
        string(&j, "watch_address")?.eq_ignore_ascii_case(address)
            && string(&j, "known_ble_address")?.eq_ignore_ascii_case(address),
        "recorded identity mismatch",
    )?;
    check(
        complete(&j) && j["capture_storage_error"].is_null(),
        "incomplete or storage error",
    )?;
    let requests = array(&j, "requests")?;
    for r in requests {
        check(
            complete(r) && r["write_error"].is_null() && r["ack_error"].is_null(),
            "incomplete request or transport error",
        )?;
        check(
            frame(&unhex(string(r, "hex")?)?, 0x70),
            "non-GET or malformed request",
        )?;
    }
    let snap = &j["raw_snapshot"];
    let bin_name = format!("{stem}.bin");
    let idx_name = format!("{stem}_INDEX.json");
    check(
        snap["filename"] == bin_name && snap["index_name"] == idx_name,
        "unexpected companion filenames",
    )?;
    let bin = bounded(&root, &bin_name, BIN_LIMIT)?;
    let idx = json(&bounded(&root, &idx_name, JSON_LIMIT)?)?;
    let digest = hash(&bin);
    check(
        num(snap, "bytes")? == bin.len() && string(snap, "sha256")?.eq_ignore_ascii_case(&digest),
        "snapshot digest/length mismatch",
    )?;
    check(
        idx["bin_filename"] == bin_name
            && num(&idx, "binary_length")? == bin.len()
            && string(&idx, "sha256")?.eq_ignore_ascii_case(&digest),
        "index digest/length mismatch",
    )?;
    let entries = array(&idx, "entries")?;
    check(entries.len() <= MAX_ENTRIES, "too many entries")?;
    let mut cursor = 0;
    let mut i = 0;
    let mut prove =
        |kind: &str, uuid: &str, parent: Option<&str>, raw: &str| -> Result<(), String> {
            let entry = entries.get(i).ok_or("index entry missing")?;
            let b = unhex(raw)?;
            let end = cursor + b.len();
            check(
                entry["kind"] == kind
                    && entry["uuid"] == uuid
                    && entry["parent"].as_str() == parent
                    && num(entry, "offset")? == cursor
                    && num(entry, "size")? == b.len(),
                "index metadata mismatch",
            )?;
            check(
                bin.get(cursor..end) == Some(b.as_slice())
                    && string(entry, "sha256")?.eq_ignore_ascii_case(&hash(&b)),
                "entry bytes/hash mismatch",
            )?;
            cursor = end;
            i += 1;
            Ok(())
        };
    for ch in array(&j, "gatt")? {
        if let Some(raw) = ch["read_hex"].as_str() {
            prove("gatt_characteristic_read", string(ch, "uuid")?, None, raw)?;
        }
        if let Some(ds) = ch["descriptor_values"].as_array() {
            for d in ds {
                if let Some(raw) = d["hex"].as_str() {
                    prove(
                        "gatt_descriptor_read",
                        string(d, "uuid")?,
                        Some(string(ch, "uuid")?),
                        raw,
                    )?;
                }
            }
        }
    }
    for n in array(&j, "notifications")? {
        let raw = string(n, "hex")?;
        check(
            num(n, "bytes")? == raw.len() / 2,
            "notification byte count mismatch",
        )?;
        prove("ble_notification", string(n, "uuid")?, None, raw)?;
    }
    check(
        i == entries.len() && cursor == bin.len(),
        "index coverage incomplete",
    )?;
    Ok(Segment {
        index,
        requests: requests.len(),
        entries: entries.len(),
        bytes: bin.len(),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct Fixture {
        root: PathBuf,
    }
    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "ls16-h007b-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            let b = [0x6f, 8, 0x80, 1, 0, 42, 0x8f];
            let digest = hash(&b);
            let j = json!({"monitor_session_id":"SYNTH","monitor_segment_index":0,"monitor_segment_final":false,"status":"monitor_segment","connected":true,"watch_address":"TEST","known_ble_address":"TEST","requests":[{"hex":"6f08700100008f"}],"gatt":[],"notifications":[{"uuid":"u","hex":"6f088001002a8f","bytes":7}],"raw_snapshot":{"filename":"SYNTH_SEG000000.bin","index_name":"SYNTH_SEG000000_INDEX.json","bytes":7,"sha256":digest}});
            let idx = json!({"bin_filename":"SYNTH_SEG000000.bin","binary_length":7,"sha256":digest,"entries":[{"kind":"ble_notification","uuid":"u","offset":0,"size":7,"sha256":digest}]});
            fs::write(root.join("SYNTH_SEG000000.bin"), b).unwrap();
            fs::write(
                root.join("SYNTH_SEG000000_INDEX.json"),
                serde_json::to_vec(&idx).unwrap(),
            )
            .unwrap();
            fs::write(
                root.join("SYNTH_SEG000000.json"),
                serde_json::to_vec(&j).unwrap(),
            )
            .unwrap();
            Self { root }
        }
        fn change(&self, name: &str, f: impl FnOnce(&mut Value)) {
            let p = self.root.join(name);
            let mut j = json(&fs::read(&p).unwrap()).unwrap();
            f(&mut j);
            fs::write(p, serde_json::to_vec(&j).unwrap()).unwrap();
        }
        fn verify(&self) -> Result<Segment, String> {
            verify(&self.root, "SYNTH", "TEST", 0)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
    #[test]
    fn valid_fixture() {
        assert_eq!(
            Fixture::new().verify().unwrap(),
            Segment {
                index: 0,
                requests: 1,
                entries: 1,
                bytes: 7
            }
        );
    }
    #[test]
    fn wrong_identity() {
        let f = Fixture::new();
        assert!(verify(&f.root, "SYNTH", "OTHER", 0).is_err());
    }
    #[test]
    fn traversal_denied() {
        let f = Fixture::new();
        assert!(verify(&f.root, "../SYNTH", "TEST", 0).is_err());
    }
    #[test]
    fn mutated_bin() {
        let f = Fixture::new();
        fs::write(f.root.join("SYNTH_SEG000000.bin"), [0; 7]).unwrap();
        assert!(f.verify().is_err());
    }
    #[test]
    fn missing_index() {
        let f = Fixture::new();
        fs::remove_file(f.root.join("SYNTH_SEG000000_INDEX.json")).unwrap();
        assert!(f.verify().is_err());
    }
    #[test]
    fn wrong_block_offset() {
        let f = Fixture::new();
        f.change("SYNTH_SEG000000_INDEX.json", |j| {
            j["entries"][0]["offset"] = json!(1)
        });
        assert!(f.verify().is_err());
    }
    #[test]
    fn json_notification_mismatch() {
        let f = Fixture::new();
        f.change("SYNTH_SEG000000.json", |j| {
            j["notifications"][0]["hex"] = json!("6f088001002b8f")
        });
        assert!(f.verify().is_err());
    }
    #[test]
    fn incomplete_denied() {
        let f = Fixture::new();
        f.change("SYNTH_SEG000000.json", |j| {
            j["capture_incomplete"] = json!(true)
        });
        assert!(f.verify().is_err());
    }
    #[test]
    fn non_get_denied() {
        let f = Fixture::new();
        f.change("SYNTH_SEG000000.json", |j| {
            j["requests"][0]["hex"] = json!("6f08710100008f")
        });
        assert!(f.verify().is_err());
    }
    #[test]
    fn wrong_companion_denied() {
        let f = Fixture::new();
        f.change("SYNTH_SEG000000.json", |j| {
            j["raw_snapshot"]["filename"] = json!("../other.bin")
        });
        assert!(f.verify().is_err());
    }
}

/// Verify an archived, successful final record and all consecutive intermediate records.
/// Repeated GATT entries across segments are occurrences, not unique measurements.
pub fn verify_session(root: &Path, session: &str, address: &str) -> Result<Vec<Segment>, String> {
    check(safe_stem(session), "invalid session stem")?;
    let root = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let final_json = json(&bounded(&root, &format!("{session}.json"), JSON_LIMIT)?)?;
    let count = final_json["monitor_segments_committed"]
        .as_u64()
        .ok_or("missing segment count")?;
    check(count <= 1000, "segment count exceeds limit")?;
    let final_seg = verify_record(&root, session, address, count, true)?;
    let mut rows = Vec::new();
    for n in 0..count {
        rows.push(verify_record(&root, session, address, n, false)?);
    }
    // A successful final record cannot omit an extra published intermediate segment.
    let prefix = format!("{session}_SEG");
    for entry in fs::read_dir(&root).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let filename = entry.file_name();
        let Some(name) = filename.to_str() else {
            continue;
        };
        if let Some(suffix) = name
            .strip_prefix(&prefix)
            .and_then(|s| s.strip_suffix(".json"))
        {
            if suffix.ends_with("_INDEX") {
                continue;
            }
            let n = suffix
                .parse::<u64>()
                .map_err(|_| "unexpected segment name")?;
            check(
                n < count && suffix == format!("{n:06}"),
                "unexpected segment beyond committed count",
            )?;
        }
    }
    rows.push(final_seg);
    Ok(rows)
}
#[cfg(test)]
mod final_tests {
    use super::*;
    use serde_json::json;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!(
                "ls16-h007c-final-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&dir).unwrap();
            let h = hash(&[]);
            for (stem, index, is_final) in [("SYNTH_SEG000000", 0, false), ("SYNTH", 1, true)] {
                let j = json!({"monitor_session_id":"SYNTH","monitor_segment_index":index,"monitor_segment_final":is_final,"monitor_segments_committed":if is_final{Some(index)}else{None},"status":if is_final{"version_read"}else{"monitor_segment"},"connected":true,"watch_address":"TEST","known_ble_address":"TEST","requests":[],"gatt":[],"notifications":[],"raw_snapshot":{"filename":format!("{stem}.bin"),"index_name":format!("{stem}_INDEX.json"),"bytes":0,"sha256":h}});
                let idx = json!({"bin_filename":format!("{stem}.bin"),"binary_length":0,"sha256":h,"entries":[]});
                fs::write(dir.join(format!("{stem}.bin")), []).unwrap();
                fs::write(
                    dir.join(format!("{stem}_INDEX.json")),
                    serde_json::to_vec(&idx).unwrap(),
                )
                .unwrap();
                fs::write(
                    dir.join(format!("{stem}.json")),
                    serde_json::to_vec(&j).unwrap(),
                )
                .unwrap();
            }
            Self(dir)
        }
        fn change(&self, f: impl FnOnce(&mut Value)) {
            let p = self.0.join("SYNTH.json");
            let mut j = json(&fs::read(&p).unwrap()).unwrap();
            f(&mut j);
            fs::write(p, serde_json::to_vec(&j).unwrap()).unwrap();
        }
        fn verify(&self) -> Result<Vec<Segment>, String> {
            verify_session(&self.0, "SYNTH", "TEST")
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn final_and_segment() {
        assert_eq!(Fixture::new().verify().unwrap().len(), 2);
    }
    #[test]
    fn missing_segment() {
        let f = Fixture::new();
        fs::remove_file(f.0.join("SYNTH_SEG000000.json")).unwrap();
        assert!(f.verify().is_err());
    }
    #[test]
    fn final_transport_failure() {
        let f = Fixture::new();
        f.change(|j| j["monitor_transport_error"] = json!(true));
        assert!(f.verify().is_err());
    }
    #[test]
    fn final_lost() {
        let f = Fixture::new();
        f.change(|j| j["monitor_disconnected"] = json!(true));
        assert!(f.verify().is_err());
    }
    #[test]
    fn final_count_mismatch() {
        let f = Fixture::new();
        f.change(|j| j["monitor_segments_committed"] = json!(0));
        assert!(f.verify().is_err());
    }
    #[test]
    fn extra_segment() {
        let f = Fixture::new();
        fs::write(f.0.join("SYNTH_SEG000001.json"), []).unwrap();
        assert!(f.verify().is_err());
    }
    #[test]
    fn final_incomplete() {
        let f = Fixture::new();
        f.change(|j| j["capture_incomplete"] = json!(true));
        assert!(f.verify().is_err());
    }
}
