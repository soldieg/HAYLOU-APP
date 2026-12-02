use ls16_digital_twin::{Button, Profile, Twin};
fn main() {
    println!("LS16 Digital Twin H001 — SYNTHETIC/OFFLINE; no BLE or B45 execution");
    let mut twin = Twin::default();
    twin.set_profile(Profile::Economy).unwrap();
    let id = twin.connect().unwrap();
    twin.enter_full_access(id, true, 60).unwrap();
    twin.press(Button::Crown).unwrap();
    twin.advance(60).unwrap();
    twin.disconnect();
    println!("Final profile: {:?}; display: {:?}; battery (synthetic): {}%; session: {:?}",twin.profile(),twin.display(),twin.battery(),twin.session());
    for event in twin.drain_events() { println!("{:?}",event); }
}
