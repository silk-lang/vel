fn main() { let mut c = 0; let mut inc = || c += 1; let r = &mut inc; r(); r(); println!("{c}"); }
