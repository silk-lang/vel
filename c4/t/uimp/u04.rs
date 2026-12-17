struct S(*const u8);
unsafe impl Send for S {}
unsafe impl Sync for S {}
fn main() { let s = S(std::ptr::null()); std::thread::spawn(move || { let _ = &s; }).join().unwrap(); println!("ok"); }
