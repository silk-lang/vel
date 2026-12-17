use std::panic::Location;
#[derive(Debug)]
struct Big { a: u64, b: u64, c: u64, l: u32 }
#[track_caller] fn big(x: u64) -> Big { Big { a: x, b: x + 1, c: x + 2, l: Location::caller().line() } }
#[track_caller] fn pair(x: u8) -> (u8, &'static Location<'static>) { (x, Location::caller()) }
#[track_caller] fn unit(v: &mut Vec<u32>) { v.push(Location::caller().column()); }
#[track_caller] fn generic<T: std::fmt::Debug>(t: T) -> String { format!("{:?}@{}", t, Location::caller()) }
#[track_caller] fn rec(n: u32) -> &'static Location<'static> { if n == 0 { Location::caller() } else { rec(n - 1) } }
#[track_caller] fn via_closure() -> &'static Location<'static> { let c = || Location::caller(); c() }
fn plain() -> &'static Location<'static> { Location::caller() }
struct W<T>(T);
impl<T: Copy + Into<u64>> W<T> {
    #[track_caller] fn get(&self, i: usize) -> u64 { if i > 0 { panic!("W {}", i) } self.0.into() }
}
trait Tr { #[track_caller] fn m(&self) -> u32 { Location::caller().line() } }
impl Tr for u8 {}
fn generic_static<T: Tr>(t: &T) -> u32 { t.m() }
#[track_caller] fn many(a: u8, b: u16, c: u32, d: u64, e: f64, f: &str, g: (u8, u8)) -> String {
    format!("{a} {b} {c} {d} {e} {f} {:?} {}", g, Location::caller())
}
fn main() {
    let b = big(1);
    println!("{} {} {} {}", b.a, b.b, b.c, b.l);
    let p = pair(3);
    println!("{} {}", p.0, p.1);
    let mut v = vec![];
    unit(&mut v);
    unit(&mut v);
    println!("{:?}", v);
    println!("{}", generic(5u8));
    println!("{}", generic("s"));
    println!("{}", rec(3));
    println!("{}", via_closure());
    println!("{}", plain());
    let w = W(7u8);
    println!("{}", w.get(0));
    let r = std::panic::catch_unwind(|| w.get(2));
    println!("{}", r.is_err());
    println!("{}", 4u8.m());
    println!("{}", generic_static(&4u8));
    println!("{}", many(1, 2, 3, 4, 5.5, "six", (7, 8)));
    let fp: fn(u64) -> Big = big;
    println!("{:?}", fp(9).l);
    let fp2: fn(u8) -> (u8, &'static Location<'static>) = pair;
    println!("{}", fp2(1).1);
    let o: Option<Big> = Some(big(2)).map(|b| b);
    println!("{}", o.unwrap().l);
}
