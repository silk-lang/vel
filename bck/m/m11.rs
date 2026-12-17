fn main() { let mut a = 5; let r = &mut a; *r = 6; let mut t = (1, 2); t.0 = 5; println!("{} {:?}", a, t); }
