fn main() { let x = [1u8, 2]; let b: &[&dyn std::fmt::Debug] = &x; let _ = b; }
