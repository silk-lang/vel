fn f<T: ?Sized>(p: *const T) -> *const u8 { p as *const u8 }
fn main() { let s: &[u16] = &[1, 2]; let q = f(s as *const [u16]); unsafe { println!("{}", *q); } let d: &dyn std::fmt::Debug = &3u8; let r = d as *const dyn std::fmt::Debug as *const u8; unsafe { println!("{}", *r); } }
