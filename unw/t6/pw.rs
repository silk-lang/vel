use std::hint::black_box;
fn main() {
    for e in 0..12u32 { print!("{} ", black_box(3u8).wrapping_pow(e)); } println!();
    for e in 0..12u32 { print!("{:?} ", black_box(-3i8).checked_pow(e)); } println!();
    for e in 0..12u32 { print!("{:?} ", black_box(-3i8).overflowing_pow(e)); } println!();
    for e in 0..12u32 { print!("{} ", black_box(-3i16).saturating_pow(e)); } println!();
    for e in 0..12u32 { print!("{} ", black_box(7u16).saturating_pow(e)); } println!();
    println!("{} {} {}", black_box(2u128).pow(127), black_box(-2i128).pow(127), black_box(10u64).pow(19));
    println!("{} {}", black_box(0u32).pow(0), black_box(-1i64).pow(u32::MAX));
    let mut v = Vec::new();
    for x in [0u64, 1, 2, 3, 4, 15, 16, 17, 99, 100, u64::MAX, 1 << 62, (1 << 32) - 1, 1 << 32] { v.push(black_box(x).isqrt()); }
    println!("{:?}", v);
    println!("{} {} {}", u8::MAX.isqrt(), u128::MAX.isqrt(), black_box(i8::MAX).isqrt());
    println!("{:?} {:?}", black_box(-1i32).checked_isqrt(), black_box(50i32).checked_isqrt());
    println!("{} {} {:?} {:?}", black_box(7u32).div_euclid(3), black_box(7u64).rem_euclid(3), 7u8.checked_div_euclid(0), 7u8.checked_rem_euclid(2));
    println!("{:?} {:?} {} {}", i32::MIN.checked_div_euclid(-1), (-7i32).checked_rem_euclid(3), i32::MIN.wrapping_div_euclid(-1), i32::MIN.wrapping_rem_euclid(-1));
    let r = std::panic::catch_unwind(|| black_box(3u8).pow(black_box(6)));
    println!("{:?}", r);
    let r = std::panic::catch_unwind(|| black_box(-4i64).isqrt());
    println!("{:?}", r.is_err());
    let r = std::panic::catch_unwind(|| black_box(4u16).div_euclid(black_box(0)));
    println!("{:?}", r.is_err());
}
