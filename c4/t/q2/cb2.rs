fn main() { let x: f64 = std::hint::black_box(27.0); println!("{} {}", x.cbrt(), 27f64.cbrt()); }
