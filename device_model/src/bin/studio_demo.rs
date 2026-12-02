use ls16_device_model::{Sensor,studio::{Studio,Settings,TransactionFault,PacketFault}};
use ls16_digital_twin::{Button,Profile};
use ls16_core_transport::Query;
use std::{env,path::Path};
fn main(){
 let path=env::args().nth(1).expect("usage: studio_demo NEW_SNAPSHOT_PATH");
 let mut s=Studio::default();s.profile(Profile::Economy).unwrap();let id=s.connect().unwrap();s.full_access(id,true,60).unwrap();
 println!("SYNTHETIC/OFFLINE; not B45 emulation or measured hardware");
 println!("Transaction: {:?}",s.apply(id,Settings{brightness:20,display_secs:10,metric:false,hour24:true},Some(TransactionFault::TimeoutAfterCommit)));
 assert!(s.pending());println!("Reconciled: {:?}",s.reconcile(id).unwrap());
 s.display_available(true);s.press(Button::Crown).unwrap();s.enable_sensor(true);s.sample(Sensor::Steps(42)).unwrap();s.enable_sensor(false);
 s.notify("synthetic test").unwrap();s.alarm(90).unwrap();
 println!("Packet fault: {:?}",s.read(Query::Battery,Some(PacketFault::Truncated)));
 s.advance(60).unwrap();assert_eq!(s.device().profile(),Profile::Economy);s.disconnect();
 s.save_new(Path::new(&path)).unwrap();let mut restored=Studio::load(Path::new(&path)).unwrap();
 assert_eq!(restored.snapshot_bytes().unwrap(),s.snapshot_bytes().unwrap());assert!(restored.device().session().is_none());
 let new=restored.connect().unwrap();assert_ne!(new,id);assert!(restored.full_access(id,true,60).is_err());restored.disconnect();
 restored.advance(30).unwrap();println!("Restored: time={} s, profile={:?}, battery={}%, display={:?}, alarms={}",restored.device().now(),restored.device().profile(),restored.device().battery(),restored.display(),restored.device().alarm_count());
 for event in restored.device().events(){println!("{event:?}");}
 println!("STUDIO_DEMO_OK");
}
