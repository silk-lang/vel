fn main() {
    let mut a: i8 = std::hint::black_box(-128); let b: i8 = std::hint::black_box(-1);
    let mut c = move || { a %= b; a };
    println!("before");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| c()));
    println!("{:?}", r.is_err());
}
