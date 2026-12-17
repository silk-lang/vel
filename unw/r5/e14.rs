fn main() { let mut a = [1, 2]; let r = &mut a[0]; let y = a[1]; *r = 2; let _ = y; }
