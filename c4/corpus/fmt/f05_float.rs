fn main() {
    println!("{}", 0.1 + 0.2);
    println!("{:?}", 0.1 + 0.2);
    println!("{} {:?}", 1e21, 1e21);
    println!("{} {:?}", 1e15, 1e16);
    println!("{} {:?}", 1e-7, 1e-7);
    println!("{} {:?}", 0.0001, 0.00001);
    println!("{} {:?}", f64::NAN, f64::NAN);
    println!("{} {:?}", -0.0, -0.0f64);
    println!("{} {:?}", f64::INFINITY, f64::NEG_INFINITY);
    println!("{} {:?}", 1.0f32 / 3.0, 1.0f64 / 3.0);
    println!("{} {:?}", 0.1f32, 0.1f32 as f64);
    println!("{} {:?}", f64::MIN_POSITIVE, 5e-324);
    println!("{} {:?}", f32::MAX, f64::MAX);
    println!("{} {}", 1.0, 100.0f32);
    println!("{:?} {:?}", 1.0, 100.0f32);
    println!("{:.2} {:.2}", f64::NAN, -1.005);
    println!("{:10.3e}|{:<12?}|", 123456.0, 2.5);
    println!("{:e} {:e} {:e}", 0.0, 1.0, f64::MAX);
    println!("{:?}", 1.0e-5f32);
    println!("{}", 123456789012345680.0f64);
    println!("{:+} {:+?}", 0.0, -0.0);
    println!("{:08.2} {:+08.2}", -3.5, 3.5);
}
