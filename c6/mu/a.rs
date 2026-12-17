fn f() { let s = String::new(); let r = &mut s; r.push('a'); }
fn g() { let t: u8 = "a"; }
fn main() { f(); g(); }
