//! Offline power lab CLI. No input device, network or hardware mode.
use ls16_power_lab_h012::*;
use serde_json::{json,Value};
fn profiles()->Result<Value,Error>{
 let mut rows=Vec::new();
 for p in Profile::ALL{
  let c=p.config();let e=simulate(p)?;
  rows.push(json!({"profile":format!("{p:?}"),"host_policy":format!("{:?}",p.host()),
   "provenance":"synthetic","classification":"estimated_logical_exposure_not_energy",
   "config":{"brightness_pct":c.brightness,"timeout_s":c.timeout,"wrist_enabled":c.wrist,"aod":false,"display_logically_suppressed":c.suppress,"native_mode_proved":false,"physical_auto_apply":false},
   "exposure":{"elapsed_s":e.elapsed_s,"display_logical_s":e.display_logical_s,"brightness_percent_seconds":e.brightness_percent_seconds,"connected_logical_s":e.connected_logical_s,"temporary_access_s":e.temporary_access_s,"queries":e.queries,"basic_queries":e.basic_queries,"extended_queries":e.extended_queries,"button_events":e.button_events,"wrist_events":e.wrist_events,"alert_events":e.alert_events,"sensor_workload_markers":e.sensor_workload_markers},
   "actual":{"energy_mwh":null,"mean_power_mw":null,"autonomy_hours":null,"battery_current_ma":null,"panel_electrical_state":null,"display_visible_state":null,"sensor_active_seconds":null,"negotiated_radio_parameters":null},"physical_operations":0}));
 }
 Ok(json!({"schema":"h012-power-lab-v1","source":"synthetic","scenarios":rows,"physical_operations":0,"measured_runs":0,"hardware_power_estimated":false}))
}
fn b(x:Bounds)->Value{json!({"point":x.point,"lower":x.lower,"upper":x.upper,"scope":format!("{:?}",x.scope)})}
fn fixtures()->Result<Value,Error>{
 let mut socs=Vec::new();let mut energies=Vec::new();
 for start in [0.,50.,100.]{for end in [0.,50.,100.]{for t in [3600.,28800.]{for ut in [0.,1.]{for q in [0.5,1.]{for a in [None,Some(0.25)]{
  socs.push(json!({"input":[start,end,t,ut,q,a],"output":b(soc(start,end,t,ut,q,a)?)}));
 }}}}}}
 for e in [0.,1.,10.]{for u in [0.,0.5,2.]{for t in [3600.,7200.]{for ut in [0.,10.]{for s in [Scope::BatteryDischarge,Scope::UsbChargeInput]{
  energies.push(json!({"input":[e,u,t,ut,if s==Scope::BatteryDischarge{"battery_discharge"}else{"usb_charge_input"}],"output":b(energy(e,u,t,ut,s)?)}));
 }}}}}
 let a=energy(20.,1.,7200.,0.,Scope::BatteryDischarge)?;let z=energy(30.,1.,7200.,0.,Scope::BatteryDischarge)?;
 let p=[Pair{id:1,order:Order::AB,comparable:true,a,b:z},Pair{id:2,order:Order::BA,comparable:true,a,b:z},Pair{id:3,order:Order::BA,comparable:true,a,b:z},Pair{id:4,order:Order::AB,comparable:true,a,b:z}];
 let s=summarize(&p)?;
 Ok(json!({"schema":"h012-math-fixtures-v1","source":"synthetic","soc":socs,"energy":energies,"pair_example":{"n":s.n,"mean_difference":s.mean,"envelope_lower":s.lower,"envelope_upper":s.upper,"direction":format!("{:?}",s.direction).to_lowercase()},"measured_runs":0}))
}
fn main(){
 let args:Vec<_>=std::env::args().skip(1).collect();
 let r=match args.as_slice(){[s] if s=="--profiles"=>profiles(),[s] if s=="--math-fixtures"=>fixtures(),_=>Err(Error::Denied)};
 match r{Ok(x)=>println!("{}",serde_json::to_string_pretty(&x).unwrap()),Err(e)=>{eprintln!("Power Lab offline rejected: {e:?}");std::process::exit(1)}}
}
