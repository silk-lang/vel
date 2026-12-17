const A: u64 = 10u64.pow(18);
const B: i32 = (-2i32).pow(5);
const N: usize = 2usize.pow(3);
const D: Option<u8> = 2u8.checked_pow(8);
const D2: Option<i8> = (-2i8).checked_pow(7);
const E: u32 = 1000u32.isqrt();
const F: (u8, bool) = 3u8.overflowing_pow(6);
const G: i16 = (-3i16).saturating_pow(11);
const G2: i16 = (-3i16).saturating_pow(12);
const H: u128 = u128::MAX.isqrt();
const I: Option<i64> = (-5i64).checked_isqrt();
const J: i64 = i64::MAX.isqrt();
const K: u8 = 3u8.wrapping_pow(5);
const L: u32 = 0u32.pow(0);
fn main() {
    let arr = [0u8; N];
    println!("{} {} {} {:?} {:?} {} {:?} {} {} {} {:?} {} {} {}", A, B, arr.len(), D, D2, E, F, G, G2, H, I, J, K, L);
    for x in [0u32, 1, 2, 3, 4, 8, 9, 10, 255, 256, 65535, u32::MAX] { print!("{} ", x.isqrt()); }
    println!();
}
