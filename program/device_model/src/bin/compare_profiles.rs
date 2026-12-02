use ls16_device_model::{Device,PowerModel};
use ls16_digital_twin::{Profile,Display};
fn case(name:&str,profile:Option<Profile>,access:bool,display:bool,sensor:bool){
 let mut d=Device::new(PowerModel::default(),100).unwrap();
 if let Some(p)=profile{let s=d.connect().unwrap();d.set_profile(p).unwrap();if access{d.full_access(s,true,3600).unwrap();}}
 if display{d.display(Display::On);}d.sensor_enabled(sensor);
 let start=d.remaining_uas();d.advance(86400).unwrap();
 let used=(start-d.remaining_uas()) as f64/3_600_000.0;
 println!("{name},{used:.3},{},{:?}",d.battery(),d.profile());
}
fn main(){
 println!("SYNTHETIC_ONLY: illustrative coefficients; not measured on LS16");
 println!("scenario,charge_consumed_mAh,rounded_remaining_percent,final_profile");
 case("offline_idle",None,false,false,false);
 case("economy",Some(Profile::Economy),false,false,false);
 case("normal",Some(Profile::Normal),false,false,false);
 case("one_hour_full_then_economy",Some(Profile::Economy),true,false,false);
 case("monitoring_sensor_on",Some(Profile::Monitoring),false,false,true);
 case("normal_display_on",Some(Profile::Normal),false,true,false);
}
