fn main() { let mut v = vec![1u8]; let r = &mut v; let c = || r[0]; r[0] = 2; c(); }
