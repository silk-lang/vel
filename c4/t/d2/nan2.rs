const A: f64 = 0.0 / 0.0;
const B: f32 = f32::INFINITY - f32::INFINITY;
const C: f64 = -f64::NAN;
static D: f64 = f64::INFINITY * 0.0;
const E: f64 = f64::NAN + 1.0;
const F: f32 = 0.0f32 % 0.0;
fn main() {
    println!("{:x} {:x} {:x} {:x} {:x} {:x}", A.to_bits(), B.to_bits(), C.to_bits(), D.to_bits(), E.to_bits(), F.to_bits());
    println!("{:?} {:?}", f64::NAN.total_cmp(&1.0), (-f64::NAN).total_cmp(&-1.0));
    let mut v = [f32::NAN, 1.0, -f32::NAN, 0.0]; v.sort_by(|a, b| a.total_cmp(b)); println!("{:?}", v.map(|x| x.is_sign_negative()));
    println!("{} {}", f64::NAN.is_sign_positive(), f64::NAN.copysign(-1.0).is_sign_negative());
}
