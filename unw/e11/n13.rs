fn main() { let s = String::from("a"); let r = &s; let c = || { let t: &String = r; t.len() }; drop(s); c(); }
