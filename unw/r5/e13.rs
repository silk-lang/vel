fn main() { let mut x = 1; let mut f = || { x += 1; }; let y = x; f(); let _ = y; }
