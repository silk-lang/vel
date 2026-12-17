use std::hint::black_box;
fn main() {
    let r = std::panic::catch_unwind(|| black_box(-4i32).isqrt()); println!("{}", r.is_err());
    let r = std::panic::catch_unwind(|| black_box(5u32).div_euclid(black_box(0))); println!("{}", r.is_err());
}
