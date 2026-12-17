fn main() { let mut s = String::new(); let r = &mut s; let c = || r.len(); let d = || r.len(); c(); d(); }
