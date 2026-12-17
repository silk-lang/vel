fn main() { let b: &mut [&dyn std::fmt::Debug] = &[&1]; let _ = b; }
