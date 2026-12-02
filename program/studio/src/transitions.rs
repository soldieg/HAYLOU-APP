//! REV78/79: symbolic local transition contract, no transport or Twin state.
use serde_json::{json, Value};
use ls16_protocol_replay::hash;

const CONTRACT: &str = include_str!("../evidence/rev78_79_contract.json");
const CONTRACT_SHA: &str = "30f159c530a2b08aa31317a2baee8c40fd3cc3a99913f697152ec9d84cadc592";
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Transition {
    pub current:u8, pub requested:u8, pub mock_flag:u8,
    pub state_write:bool, pub callback_labels:Vec<&'static str>,
    pub driver_path_static:Option<&'static str>, pub local_gate_static:Option<&'static str>,
}
impl Transition {
    pub fn projected_state(&self)->u8 { if self.state_write {self.requested} else {self.current} }
    pub fn physical_effect_verified(&self)->bool {false}
    fn fixture(&self)->Value {
        json!({"current":self.current,"requested":self.requested,"mock_flag":self.mock_flag,
            "state_write":self.state_write,"callback_labels":self.callback_labels,
            "driver_path_static":self.driver_path_static,"local_gate_static":self.local_gate_static,
            "physical_effect_verified":self.physical_effect_verified()})
    }
}
pub fn evaluate(current:u8, requested:u8, mock_flag:u8)->Result<Transition,String>{
    if current>4 || requested>4 || mock_flag>1 {return Err("Invalid numeric state or mock flag".into());}
    // Classification attaches to the pair; even a selected callback is not a guaranteed driver effect.
    let (labels,path,gate):(&[&str],&str,&str)=match (current,requested){
        (0,1)=>(&["0x10"],"no_direct_path_resolved","not classified"),
        (0,2)|(1,2)=>(&["0x14"],"off_sleep_path","conditional entry flag"),
        (0,3)|(2,3)=>(&["0x18"],"off_sleep_path","conditional entry flag"),
        (0,4)|(1,4)|(2,4)|(3,4)=>(&["0x4"],"off_sleep_path","no selected local early-return gate"),
        (1,0)=> (if mock_flag==0 {&["0x1c"]} else {&[]},"no_direct_path_resolved","not classified"),
        (2,0)=>(&["0x20","0x1c"],"wake_path","conditional restore flag"),
        (3,0)=>(&["0x24"],"wake_path","conditional restore flag"),
        (4,0)=>(&["0x0"],"wake_path","no selected local early-return gate"),
        _=>(&[],"",""),
    };
    let state_write=!path.is_empty();
    Ok(Transition{current,requested,mock_flag,state_write,callback_labels:labels.to_vec(),
        driver_path_static:state_write.then_some(path),local_gate_static:state_write.then_some(gate)})
}
pub fn verify_contract()->Result<usize,String>{
    if hash(CONTRACT.as_bytes())!=CONTRACT_SHA{return Err("REV78/79 fixture digest mismatch".into());}
    let data:Value=serde_json::from_str(CONTRACT).map_err(|e|e.to_string())?;
    if data["schema_version"]!=1 || data["id"]!="INT-001" || data["status"]!="pass" {return Err("Contract metadata mismatch".into());}
    let cases=data["cases"].as_array().ok_or("Missing cases")?;
    if cases.len()!=50 {return Err("Expected 50 cases".into());}
    let mut seen=std::collections::BTreeSet::new();
    for c in cases{
        let get=|k:&str|->Result<u8,String>{
            c[k].as_u64().and_then(|n|u8::try_from(n).ok()).ok_or_else(||format!("Invalid {k}"))
        };
        let (a,b,f)=(get("current")?,get("requested")?,get("mock_flag")?);
        if !seen.insert((a,b,f)) || evaluate(a,b,f)?.fixture()!=*c {return Err(format!("Duplicate or divergent case {a}->{b}, flag {f}"));}
    }
    Ok(seen.len())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn all_50_frozen_cases(){assert_eq!(verify_contract().unwrap(),50);}
    #[test]fn counts(){let mut writes=0;let mut counts=[0;3];let mut gates=0;for a in 0..5{for b in 0..5{for f in 0..2{
        let t=evaluate(a,b,f).unwrap();writes+=usize::from(t.state_write);assert!(!t.physical_effect_verified());
        if f==0{match t.driver_path_static{Some("off_sleep_path")=>counts[0]+=1,Some("wake_path")=>counts[1]+=1,Some("no_direct_path_resolved")=>counts[2]+=1,None=>{},_=>panic!("path")};gates+=usize::from(t.local_gate_static.is_some_and(|s|s.starts_with("conditional")));}}}}
        assert_eq!((writes,counts,gates),(26,[8,3,2],6));}
    #[test]fn one_to_zero_flag(){let a=evaluate(1,0,0).unwrap();let b=evaluate(1,0,1).unwrap();assert_eq!(a.callback_labels,vec!["0x1c"]);assert!(b.callback_labels.is_empty());assert!(a.state_write&&b.state_write);assert_eq!(a.projected_state(),0);assert_eq!(b.projected_state(),0);}
    #[test]fn two_to_zero_order(){for f in 0..2{let t=evaluate(2,0,f).unwrap();assert_eq!(t.callback_labels,vec!["0x20","0x1c"]);assert_eq!(t.local_gate_static,Some("conditional restore flag"));}}
    #[test]fn no_write_is_distinct(){for a in 0..5{for b in 0..5{for f in 0..2{let t=evaluate(a,b,f).unwrap();if !t.state_write{assert_eq!(t.projected_state(),a);assert!(t.callback_labels.is_empty());assert_eq!((t.driver_path_static,t.local_gate_static),(None,None));}}}}}
    #[test]fn reject_invalid(){for x in 5..=255{assert!(evaluate(x,0,0).is_err());assert!(evaluate(0,x,0).is_err());}for f in 2..=255{assert!(evaluate(0,0,f).is_err());}}
}
