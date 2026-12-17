fn main() {
    let a = std::hint::black_box(i32::MIN); let b = std::hint::black_box(-1i32);
    let r = std::panic::catch_unwind(|| a / b); println!("{}", r.is_err());
    let r = std::panic::catch_unwind(|| a % b); println!("{}", r.is_err());
    let r = std::panic::catch_unwind(|| a + b); println!("{}", r.is_err());
    let z = std::hint::black_box(0i32);
    let r = std::panic::catch_unwind(|| a / z); println!("{}", r.is_err());
}
