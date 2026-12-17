fn main() { let mut c = 0; let mut inc = || c += 1; let mut outer = || { inc(); inc(); }; outer(); println!("{c}"); }
