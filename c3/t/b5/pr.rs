#[inline(never)] fn clobber(n: u64) -> u64 { let a = [n; 64]; a.iter().sum() }
#[inline(never)] fn a() -> &'static f64 { &(1.5f32 as f64) }
#[inline(never)] fn b() -> &'static (i8, u64, char) { &(-3i32 as i8, -1i8 as u64, 97u8 as char) }
#[inline(never)] fn c() -> &'static i32 { &!3i32 }
#[inline(never)] fn d() -> &'static f64 { &(3i32 as f64) }
#[inline(never)] fn e() -> &'static u8 { &(2.5f64 as u8) }
#[inline(never)] fn f() -> &'static i8 { &(300.7f32 as i8) }
#[inline(never)] fn g() -> &'static (f32, u128, i128, bool) { &(-0.1f64 as f32, -1.0f64 as u128, -7i64 as i128, !true) }
#[inline(never)] fn h() -> &'static [f32; 3] { &[1.0f64 as f32, -(2.5f32), u64::MAX as f32] }
#[inline(never)] fn i() -> &'static f64 { &(-(1.0f32 as f64)) }
#[inline(never)] fn j() -> &'static u16 { &-(-3i16) as &i16 as &_ ; &(!0u16) }
#[inline(never)] fn k() -> &'static f64 { &(i128::MIN as f64) }
#[inline(never)] fn l() -> &'static i64 { &(f64::NAN as i64) }
fn main() {
    let (ra, rb, rc, rd, re, rf, rg, rh, ri, rj, rk, rl) = (a(), b(), c(), d(), e(), f(), g(), h(), i(), j(), k(), l());
    println!("{}", clobber(3));
    println!("{} {:?} {} {} {} {} {:?} {:?} {} {} {} {}", ra, rb, rc, rd, re, rf, rg, rh, ri, rj, rk, rl);
}
