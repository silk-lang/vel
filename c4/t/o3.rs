fn main() {
    let mut a: i8 = std::hint::black_box(-128); let b: i8 = std::hint::black_box(-1);
    let r = std::panic::catch_unwind(move || { a %= b; a });
    println!("{:?}", r.is_err());
}
