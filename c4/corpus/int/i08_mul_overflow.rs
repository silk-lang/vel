fn main() {
    let v = std::hint::black_box(i32::MAX);
    let w = std::hint::black_box(-1i32);
    println!("{}", v.wrapping_mul(2));
    let r = std::panic::catch_unwind(|| v * 2);
    println!("{}", r.is_err());
    println!("{}", i32::MIN / w);
}
