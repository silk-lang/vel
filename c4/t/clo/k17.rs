fn main() { let mut c = 0; let mut inc = || c += 1; for _ in 0..3 { inc(); } println!("{c}"); }
