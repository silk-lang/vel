use std::panic::catch_unwind as cu;
fn main() {
    let _ = cu(|| std::hint::black_box(10i32).div_euclid(std::hint::black_box(0)));
    let _ = cu(|| std::hint::black_box(10i32).rem_euclid(std::hint::black_box(0)));
    let _ = cu(|| std::hint::black_box(10u32).div_euclid(std::hint::black_box(0)));
    let _ = cu(|| std::hint::black_box(0u32).ilog2());
    let _ = cu(|| std::hint::black_box(0u32).ilog10());
    let _ = cu(|| std::hint::black_box(10u32).div_ceil(std::hint::black_box(0)));
    let _ = cu(|| std::hint::black_box(10u32).next_multiple_of(std::hint::black_box(0)));
    let _ = cu(|| std::hint::black_box(-1i32).isqrt());
    let _ = cu(|| std::hint::black_box(i32::MIN).abs());
    let _ = cu(|| std::hint::black_box(2i32).pow(std::hint::black_box(40)));
    let _ = cu(|| std::hint::black_box(i32::MIN) / std::hint::black_box(-1));
}
