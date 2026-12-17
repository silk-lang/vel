use std::ops::Neg;
fn neg<T: Neg<Output = T>>(t: T) -> T { -t }
const C: i8 = -128;
const D: i64 = -(1 << 40);
static E: [i16; 2] = [-1, -32768];
fn main() {
    let a: i64 = -5; let mut v = Vec::new(); v.push(-1); v.push(2i8);
    let arr = [-1i32; 3]; let x = -7; let y: i16 = x;
    let m = match a { -5 => "m5", _ => "o" };
    let f = -1.5; let g: f32 = -2.0;
    let h = -(3 as i32); let k = (-3) as i64 as u64; let n = -(-4);
    let w = neg(9i32) + neg(1) ; let z = -y as i32;
    let s = -1i32 as u8; let t = 255u8 as i8; let u = !0 as u8; let q = 200 as u8 as i8;
    println!("{} {:?} {:?} {} {} {} {} {} {} {} {} {} {} {}", a, v, arr, y, m, f, g, h, k, n, w, z, C, D);
    println!("{:?} {} {} {} {}", E, s, t, u, q);
}
