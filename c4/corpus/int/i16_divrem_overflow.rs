fn main() {
    let mut v: Vec<i64> = vec![i64::MIN, 7, -9];
    let d: Vec<i64> = vec![-1, 2, -1];
    for i in 1..3 { v[i] /= d[i]; println!("{}", v[i]); }
    let mut a: i8 = -128; let b: i8 = std::hint::black_box(-1);
    let r = std::panic::catch_unwind(move || { a %= b; a });
    println!("{:?}", r.is_err());
    let x: isize = std::hint::black_box(isize::MIN);
    println!("{}", x / 2);
    let y: i128 = std::hint::black_box(i128::MIN);
    let r2 = std::panic::catch_unwind(|| y / std::hint::black_box(-1));
    println!("{}", r2.is_err());
    let u: u32 = std::hint::black_box(7); let mut w = u; w /= 2; println!("{}", w);
    let z: i32 = std::hint::black_box(0);
    let mut q = 5i32; q /= z; println!("{}", q);
}
