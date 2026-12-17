#[derive(Debug, Clone, Copy)] struct F { a: bool, b: bool }
fn ops(x: bool, y: bool) -> (bool, bool, bool) { (x & y, x | y, x ^ y) }
fn main() {
    let args = std::env::args().count() > 0;
    for &(x, y) in [(false, false), (false, true), (true, false), (true, true)].iter() {
        let (a, o, xo) = ops(x, y);
        let r = &x;
        println!("{} {} {} {} {} {} {}", a, o, xo, r & y, x | &y, r ^ &y, !r);
        let mut m = x; m &= y; let mut n = x; n |= &y; let mut q = x; q ^= y;
        println!("{} {} {}", m, n, q);
    }
    let mut f = F { a: args, b: false };
    f.a &= f.b; f.b |= !f.a;
    let g = f.a ^ f.b;
    let v = vec![true, false, true];
    let all = v.iter().fold(true, |acc, b| acc & b);
    let any = v.iter().fold(false, |acc, &b| acc | b);
    let par = v.iter().fold(false, |acc, b| acc ^ *b);
    println!("{:?} {} {} {} {}", f, g, all, any, par);
    let n = &-3i64; let k = &7u8; let fl = &2.5f64;
    println!("{} {} {} {}", -n, !k, -fl, !&true);
}
