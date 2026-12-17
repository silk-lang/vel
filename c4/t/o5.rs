fn f(mut a: i8, b: i8) -> i8 { a %= b; a }
fn g(a: i8, b: i8) -> i8 { a % b }
fn main() {
    let b: i8 = std::hint::black_box(-1);
    println!("{:?}", std::panic::catch_unwind(move || g(-128, b)).is_err());
    println!("{:?}", std::panic::catch_unwind(move || f(-128, b)).is_err());
}
