fn main() { println!("{} {} {:.4} {}", 27f64.cbrt(), (-8f32).cbrt(), 2f64.cbrt(), 0f64.cbrt()); println!("{:?} {:?}", f64::NAN.cbrt().is_nan(), f32::INFINITY.cbrt()); }
