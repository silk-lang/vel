fn main() {
    let mut s: u64 = 0x9e3779b97f4a7c15;
    let mut h64: u64 = 0;
    let mut h32: u64 = 0;
    for i in 0..200000u64 {
        s ^= s << 13; s ^= s >> 7; s ^= s << 17;
        let x = f64::from_bits(s);
        let y = x.cbrt();
        h64 = h64.wrapping_mul(31).wrapping_add(y.to_bits() ^ i);
        let xf = f32::from_bits((s >> 32) as u32);
        h32 = h32.wrapping_mul(31).wrapping_add(xf.cbrt().to_bits() as u64);
    }
    println!("{:x} {:x}", h64, h32);
    for v in [1.0f64, 8.0, 27.0, 64.0, 1e-310, -5e-324, 0.001, 1e300, 3.0, 2.0, -0.0, 6.4e1, 1.0/3.0] {
        println!("{:?} {:?}", v.cbrt(), (v as f32).cbrt());
    }
}
