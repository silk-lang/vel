fn main() { let mut p = (String::new(), String::new()); let mut c = || { p.0.len(); p.1.push('a'); let _ = &p; }; let _ = &p.0; c(); }
