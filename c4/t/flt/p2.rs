fn main() {
    let mut s = 88172645463325252u64;
    let mut h = [0u64; 24];
    for i in 0..20000 {
        s ^= s << 13; s ^= s >> 7; s ^= s << 17;
        let v = match i % 3 { 0 => (s % 2000000) as f64 / 1000.0 - 1000.0, 1 => (s % 2000) as f64 / 1000.0 - 1.0, _ => f64::from_bits(s) };
        if !v.is_finite() { continue; }
        let w = v as f32;
        let r = [v.atanh().to_bits(), v.asinh().to_bits(), v.acosh().to_bits(), v.exp().to_bits(), v.ln().to_bits(), v.sin().to_bits(),
            v.powf(0.37).to_bits(), v.hypot(1.3).to_bits(), v.mul_add(1.1, -0.3).to_bits(), v.rem_euclid(1.7).to_bits(), v.div_euclid(-1.7).to_bits(), v.log(7.0).to_bits(),
            w.atanh().to_bits() as u64, w.asinh().to_bits() as u64, w.acosh().to_bits() as u64, w.exp().to_bits() as u64, w.ln().to_bits() as u64, w.tan().to_bits() as u64,
            w.powf(0.37).to_bits() as u64, w.hypot(1.3).to_bits() as u64, w.mul_add(1.1, -0.3).to_bits() as u64, w.rem_euclid(1.7).to_bits() as u64, w.exp_m1().to_bits() as u64, w.log(7.0).to_bits() as u64];
        for k in 0..24 { h[k] = h[k].wrapping_mul(31).wrapping_add(if (r[k] & 0x7ff8_0000_0000_0000) == 0x7ff8_0000_0000_0000 || (r[k] & 0x7fc0_0000) == 0x7fc0_0000 && r[k] >> 32 == 0 { 1 } else { r[k] }); }
    }
    println!("{:?}", h);
}
