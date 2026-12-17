fn get<const N: usize>(a: [u8; N], i: usize) -> u8 { if i < N { a[i] } else { 0 } }
fn main() {
    let a = [1, 2, 3];
    let mut i = 0; let mut s = 0;
    while i < 3 { s += a[i]; i += 1; }
    for j in 0..3 { s += a[j]; }
    let x = 1; let r = match x { 0 => a[7], _ => a[1] };
    let k = 2; let idx = if k > 5 { 9 } else { 0 };
    let mut w = 255u8; w = w.wrapping_add(1);
    let sh = 1u64 << 63; let ng = -8i32 >> 1; let b8 = 1u8 << 7u32; let d = 7 / 2; let m = -7 % 3;
    let c = 300i32 as u8; let v = [0u8; 4]; let z = v[3];
    let big = i64::MAX; let q = big.checked_add(1);
    let t = (5u32, 6u32); let tt = t.0 - 5;
    let mut acc = 0u8; for _ in 0..3 { acc += 100; acc -= 100; }
    let nn = if false { 1u8 + 255 } else { 0 };
    println!("{} {} {} {} {} {} {} {} {} {} {} {:?} {} {} {} {}", s, r, a[idx], w, sh, ng, b8, d, m, c, z, q, tt, acc, nn, get([1, 2], 5));
}
