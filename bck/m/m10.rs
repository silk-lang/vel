fn main() { let mut a = 5; let r = &mut a; let rr = &r; **rr = 6; println!("{}", a); }
