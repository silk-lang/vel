fn main() { let mut x = 1; let r = &mut x; x = 3; *r = 2; }
