use std::sync::atomic::{AtomicBool,Ordering};
static ENGLISH:AtomicBool=AtomicBool::new(!cfg!(test));
pub fn english()->bool{ENGLISH.load(Ordering::Relaxed)}
pub fn set_english(value:bool){ENGLISH.store(value,Ordering::Relaxed)}
pub fn tr<'a>(pt:&'a str,en:&'a str)->&'a str{if english(){en}else{pt}}
pub fn init(){
 let locale=std::env::var("LC_ALL").or_else(|_|std::env::var("LC_MESSAGES")).or_else(|_|std::env::var("LANG")).unwrap_or_else(|_|{
 #[cfg(windows)]{let mut buf=[0u16;85];#[link(name="kernel32")]unsafe extern "system"{fn GetUserDefaultLocaleName(buffer:*mut u16,count:i32)->i32;}
 let n=unsafe{GetUserDefaultLocaleName(buf.as_mut_ptr(),buf.len() as i32)};if n>1{String::from_utf16_lossy(&buf[..n as usize-1])}else{String::new()}}
 #[cfg(not(windows))]{String::new()}
 });
 set_english(!locale.to_ascii_lowercase().starts_with("pt"));
}
