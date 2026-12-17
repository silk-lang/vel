fn main() { let z = std::hint::black_box(0); if z == 0 { panic!("x {}", z); } }
