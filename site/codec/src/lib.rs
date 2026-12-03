use ls16_protocol_metadata_screen_v3::{clock_payload, modules, ota_evidence, FIND_WATCH};
use ls16_protocol_common_v2::{self as common, Policy};
use std::sync::Mutex;

static BUFFER: Mutex<[u8; 96]> = Mutex::new([0; 96]);
static MODULES: Mutex<[u32; 8]> = Mutex::new([0; 8]);

#[unsafe(no_mangle)]
pub extern "C" fn put_byte(index: usize, byte: u8) {
    if let Some(slot) = BUFFER.lock().unwrap().get_mut(index) {
        *slot = byte;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn get_byte(index: usize) -> u8 {
    BUFFER.lock().unwrap().get(index).copied().unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn decode_modules(length: usize) -> bool {
    let buffer = BUFFER.lock().unwrap();
    let Some(decoded) = buffer.get(..length).and_then(|body| modules(body).ok()) else {
        return false;
    };
    for (slot, word) in MODULES.lock().unwrap().iter_mut().zip(decoded.words) {
        *slot = word.word;
    }
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn module_word(index: usize) -> u32 {
    MODULES.lock().unwrap().get(index).copied().unwrap_or(0)
}

fn diagnosis_fields(kind: u8, body: &[u8]) -> Option<Vec<u32>> {
    let one = |value| Some(vec![value]);
    match (kind, body) {
        (1, [2, 8, words @ ..]) if words.len() == 8 => Some(
            words.chunks_exact(4).map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap())).collect()
        ),
        (2, _) => {
            let mut storage = None;
            let mut rest = body;
            while !rest.is_empty() {
                let [tag, len, tail @ ..] = rest else { return None };
                let (bytes, next) = tail.split_at_checked(usize::from(*len))?;
                if *tag == 15 {
                    if storage.is_some() || !(1..=4).contains(len) { return None; }
                    let mut padded = [0; 4];
                    padded[..bytes.len()].copy_from_slice(bytes);
                    let value = u32::from_le_bytes(padded);
                    if value > i32::MAX as u32 { return None; }
                    storage = Some(value);
                }
                rest = next;
            }
            one(storage?)
        }
        (3, codes) if codes.len() == 8 => Some(codes.iter().copied().map(u32::from).collect()),
        (4, [language]) => one(u32::from(*language)),
        (5..=7, _) => one(u32::from(common::indicator(body, kind - 5)?)),
        (8..=9, _) => one(u32::from(common::mask_bit(body, if kind == 8 { 14 } else { 24 })?.1)),
        (10, _) => one(u32::from(common::heart_alarm(body, Policy::Validated)?.flag_raw)),
        (11, _) => one(common::social(body)?.1),
        (12, _) => one(u32::from(common::sedentary(body, Policy::Validated)?.interval_raw)),
        _ => None,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn decode_diagnosis(kind: u8, length: usize) -> usize {
    let buffer = BUFFER.lock().unwrap();
    let Some(values) = buffer.get(..length).and_then(|body| diagnosis_fields(kind, body)) else {
        return 0;
    };
    for (slot, value) in MODULES.lock().unwrap().iter_mut().zip(values.iter().copied()) {
        *slot = value;
    }
    values.len()
}

#[cfg(test)]
#[test]
fn diagnosis_rejects_bad_lengths_and_ambiguous_storage() {
    assert_eq!(diagnosis_fields(2, &[15, 2, 0x34, 0x12]), Some(vec![0x1234]));
    assert_eq!(diagnosis_fields(2, &[15, 1, 0, 15, 1, 1]), None);
    assert_eq!(diagnosis_fields(7, &[2, 1, 0]), Some(vec![0]));
    assert_eq!(diagnosis_fields(7, &[2, 1, 2]), None);
}

#[unsafe(no_mangle)]
pub extern "C" fn encode_clock(year: u16, month: u8, day: u8, hour: u8, minute: u8, second: u8, offset_minutes: i16) -> bool {
    let Some(payload) = clock_payload(year, [month, day, hour, minute, second], offset_minutes) else {
        return false;
    };
    BUFFER.lock().unwrap()[..payload.len()].copy_from_slice(&payload);
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn find_watch() -> u8 {
    FIND_WATCH[0]
}

#[unsafe(no_mangle)]
pub extern "C" fn archive_evidence(length: usize) -> u8 {
    let buffer = BUFFER.lock().unwrap();
    buffer.get(..length)
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .map_or(0, |model| ota_evidence(model) as u8)
}

#[unsafe(no_mangle)]
pub extern "C" fn brightness_level(index: usize) -> u32 {
    common::B45_BRIGHTNESS_LEVELS.get(index).copied().unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn language_list_size(length: usize) -> usize {
    let buffer = BUFFER.lock().unwrap();
    buffer.get(..length).and_then(common::supported_languages).map_or(0, |list| list.len())
}

#[unsafe(no_mangle)]
pub extern "C" fn screen_switch_bit(kind: u8) -> u8 {
    match kind {
        1 => 14,
        2 => 24,
        _ => 255,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn screen_mask_matches(kind: u8, enabled: bool, before: u32, after: u32) -> bool {
    let Some(bit) = 1u32.checked_shl(u32::from(screen_switch_bit(kind))) else { return false };
    after == (before & !bit) | if enabled { bit } else { 0 }
}
