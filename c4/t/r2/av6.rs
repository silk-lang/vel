#[derive(Debug)]
enum G<T> { P { v: T }, Q(T, u8), N }
type GI = G<i64>;
type GA<T> = G<T>;
#[derive(Debug)]
struct Pt<T> { x: T, y: T }
type PF = Pt<f32>;
struct Tu(u8, u16);
type TA = Tu;
mod m { pub enum E { A(u8), B { z: i8 } } }
type ME = m::E;
fn main() {
    let a = GI::P { v: 5 };
    let b = GA::Q("s", 2);
    let c: GA<u8> = GA::N;
    let p = PF { x: 1.5, y: 2.0 };
    let t = Tu(1, 2);
    let Tu(t0, t1) = t; let _: TA = Tu(0, 0);
    let PF { x, .. } = p;
    if let GI::P { v } = a { println!("{v}"); }
    match b { GA::Q(s, n) => println!("{s} {n}"), _ => {} }
    println!("{:?} {x} {t0} {t1}", c);
    for e in [ME::A(3), ME::B { z: -1 }] {
        match e { ME::A(q) => println!("A{q}"), ME::B { z } => println!("B{z}") }
    }
    let r = PF { y: 1.0, ..Pt { x: 9.0, y: 0.0 } };
    println!("{:?}", r);
}
