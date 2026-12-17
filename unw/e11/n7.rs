fn main() { let mut s = String::new(); let r = &mut s; let mut c = || r.push('a'); let d = || r.len(); c(); d(); }
