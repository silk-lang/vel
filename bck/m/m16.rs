fn main() { let mut x = 1; let mut c = || { x = 2; }; c(); println!("{}", x); }
