use std::time::Duration;
fn main() {
    let e = Duration::try_from_secs_f64(-1.0).unwrap_err();
    println!("{} | {:?}", e, e);
    let e = Duration::try_from_secs_f32(f32::NAN).unwrap_err();
    println!("{} | {:?}", e, e);
    std::panic::set_hook(Box::new(|i| eprintln!("{}", i.payload_as_str().unwrap_or("?"))));
    let _ = std::panic::catch_unwind(|| Duration::from_secs_f64(f64::INFINITY));
    let _ = std::panic::catch_unwind(|| Duration::from_secs_f32(-2.0));
    let _ = std::panic::catch_unwind(|| i64::from_str_radix("1", std::hint::black_box(37)));
}
