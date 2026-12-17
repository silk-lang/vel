trait Lim { const L: i32; } fn cls(x: i32) -> u8 { match x { A::L => 1, _ => 2 } }
struct A; impl Lim for A { const L: i32 = -3; }
struct W; impl W { const Z: (u8, char) = (0, 'z'); const ON: bool = true; }
#[derive(PartialEq, Eq, Clone, Copy, Debug)] enum K { X, Y(i8) }
impl K { const Y1: K = K::Y(1); }
#[derive(PartialEq, Eq)] struct P { a: i64, b: K }
const PP: P = P { a: 7, b: K::Y1 };
fn f1(v: (u8, char)) -> u8 { match v { W::Z => 1, (0, _) => 2, _ => 3 } }
fn f2(v: Option<K>) -> u8 { match v { Some(K::Y1) => 1, Some(K::Y(_)) | Some(K::X) => 2, None => 3 } }
fn f3(v: u8) -> u8 { match v { 0..=254 => 1, u8::MAX => 2 } }
fn f4(v: i16) -> u8 { match v { i16::MIN | i16::MAX => 1, x @ 0..=10 => x as u8 + 10, _ => 3 } }
fn f5(b: bool) -> u8 { match b { W::ON => 1, false => 2 } }
fn f6(p: &P) -> u8 { match p { &PP => 1, P { a: 7, .. } => 2, _ => 3 } }
fn f7(s: &[u32]) -> u8 { match s { [u32::MAX, ..] => 1, [_, u32::MIN] => 2, _ => 3 } }
fn f8(v: u64) -> bool { matches!(v, u64::MAX | 0) }
fn f9(v: Option<usize>) -> usize { let Some(usize::MAX) = v else { return 0 }; 1 }
fn main() {
    println!("{} {}", cls(-3), cls(3));
    println!("{} {} {}", f1((0, 'z')), f1((0, 'a')), f1((1, 'z')));
    println!("{} {} {} {}", f2(Some(K::Y(1))), f2(Some(K::Y(2))), f2(Some(K::X)), f2(None));
    println!("{} {}", f3(3), f3(255));
    println!("{} {} {} {}", f4(i16::MIN), f4(i16::MAX), f4(5), f4(50));
    println!("{} {}", f5(true), f5(false));
    println!("{} {} {}", f6(&P { a: 7, b: K::Y(1) }), f6(&P { a: 7, b: K::X }), f6(&P { a: 1, b: K::X }));
    println!("{} {} {}", f7(&[u32::MAX, 1]), f7(&[3, 0]), f7(&[3]));
    println!("{} {} {}", f8(u64::MAX), f8(0), f8(1));
    println!("{} {}", f9(Some(usize::MAX)), f9(Some(1)));
    if let K::Y1 = K::Y(1) { println!("yes"); }
}
