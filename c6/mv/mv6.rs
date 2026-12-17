fn main() { let x: i32; let mut i = 0; while i < 2 { if i == 1 { println!("{}", x); } i += 1; } let s = String::new(); let mut n = 0; loop { n += 1; if n > 3 { break; } let t = s; drop(t); } }
