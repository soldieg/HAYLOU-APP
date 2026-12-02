use ls16_device_model::{Device,Sensor};
use ls16_digital_twin::Profile;
fn main(){
 let mut d=Device::default();let s=d.connect().unwrap();d.set_profile(Profile::Economy).unwrap();
 let low=d.current_ua();d.full_access(s,true,60).unwrap();let high=d.current_ua();
 d.sensor_enabled(true);d.inject_sample(Sensor::HeartRate(72)).unwrap();d.sensor_enabled(false);
 d.notify("synthetic notification").unwrap();d.alarm(90).unwrap();d.advance(120).unwrap();
 println!("SYNTHETIC ONLY; illustrative current model, not measured LS16 power");
 println!("Economy: {low} uA; Full access: {high} uA; final profile: {:?}; battery: {}%",d.profile(),d.battery());
 for event in d.events(){println!("{:?}",event);}
 println!("Samples: {}; notifications: {}; virtual clock: {}s",d.samples().len(),d.notifications().len(),d.now());
}
