fn main() {
    let b: i8 = std::hint::black_box(0);
    let r = std::panic::catch_unwind(move || { let mut a = 5i8; a %= b; a });
    println!("{:?}", r.is_err());
    let r = std::panic::catch_unwind(move || { 5i8 % b });
    println!("{:?}", r.is_err());
}
