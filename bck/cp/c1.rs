struct S;
impl S { const C: u32 = 4; }
trait T { const K: u32; }
impl T for S { const K: u32 = 9; }
const TOP: u32 = 5;
#[derive(PartialEq, Eq, Debug, Clone, Copy)] enum E { A, B(u8) }
impl E { const BA: E = E::B(1); }
const ER: &str = "hi";
const TUP: (u8, u8) = (1, 2);
struct W(u32);
impl W { fn f(&self) -> u8 { match self.0 { Self::LIM => 1, _ => 2 } } const LIM: u32 = 3; }
fn m(x: u32) -> u8 { match x { u32::MAX => 1, 0..=7 => 2, _ => 3 } }
fn m2(x: u32) -> u8 { match x { S::C => 1, <S as T>::K => 2, TOP => 3, _ => 4 } }
fn m3(x: Option<u32>) -> u8 { match x { Some(S::C) | Some(TOP) => 1, Some(u32::MIN) => 2, _ => 3 } }
fn m4(e: E) -> u8 { match e { E::BA => 1, E::B(_) => 2, E::A => 3 } }
fn m5(s: &str) -> u8 { match s { ER => 1, _ => 2 } }
fn m6(t: (u8, u8)) -> u8 { match t { TUP => 1, (1, _) => 2, _ => 3 } }
fn m7(x: i64) -> u8 { match x { i64::MIN => 1, i64::MAX => 2, _ => 3 } }
fn m8(x: char) -> u8 { match x { char::MAX => 1, 'a' => 2, _ => 3 } }
fn main() {
    println!("{} {} {}", m(u32::MAX), m(3), m(100));
    println!("{} {} {} {}", m2(4), m2(9), m2(5), m2(6));
    println!("{} {} {} {}", m3(Some(4)), m3(Some(5)), m3(Some(0)), m3(None));
    println!("{} {} {}", m4(E::B(1)), m4(E::B(2)), m4(E::A));
    println!("{} {}", m5("hi"), m5("x"));
    println!("{} {} {}", m6((1, 2)), m6((1, 3)), m6((0, 0)));
    println!("{} {} {}", m7(i64::MIN), m7(i64::MAX), m7(0));
    println!("{} {} {}", m8(char::MAX), m8('a'), m8('b'));
    println!("{} {}", W(3).f(), W(4).f());
}
