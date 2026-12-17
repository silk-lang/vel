fn main() {
    let v: Vec<i32> = (1..=10).collect();
    for n in 1..=11 {
        let a: Vec<&[i32]> = v.rchunks(n).collect();
        let b: Vec<&[i32]> = v.rchunks(n).rev().collect();
        let e: Vec<&[i32]> = v.rchunks_exact(n).collect();
        let f: Vec<&[i32]> = v.rchunks_exact(n).rev().collect();
        println!("{} {:?} {:?} {:?} {:?} {:?} {} {}", n, a, b, e, f, v.rchunks_exact(n).remainder(), v.rchunks(n).len(), v.rchunks_exact(n).len());
    }
    let mut w = v.clone();
    for (i, c) in w.rchunks_mut(3).enumerate() { for x in c.iter_mut() { *x += 100 * i as i32; } }
    println!("{:?}", w);
    let mut w = v.clone();
    for c in w.rchunks_mut(4).rev() { c.reverse(); }
    println!("{:?}", w);
    let mut w = v.clone();
    let mut it = w.rchunks_exact_mut(3);
    for c in &mut it { c[0] = 0; }
    println!("{:?}", it.into_remainder());
    let mut w = v.clone();
    for c in w.rchunks_exact_mut(4).rev() { c[3] = -1; }
    println!("{:?}", w);
    let empty: [u8; 0] = [];
    println!("{} {}", empty.rchunks(2).count(), empty.rchunks_exact(2).count());
    let mut it = v.rchunks(3);
    println!("{:?} {:?} {:?} {:?}", it.next(), it.next_back(), it.nth(0), it.size_hint());
    let c = v.rchunks(4).clone().last();
    println!("{:?}", c);
    let r = std::panic::catch_unwind(|| v.rchunks(0).count());
    println!("{}", r.is_err());
}
