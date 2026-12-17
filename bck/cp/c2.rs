#[derive(PartialEq, Eq, Debug, Clone, Copy)] enum E { A, B(u8) }
const EB: E = E::B(1);
const ER: &str = "hi";
const TUP: (u8, u8) = (1, 2);
const TOP: u32 = 5;
#[derive(PartialEq, Eq)] struct P { x: i32, y: i32 }
const PO: P = P { x: 1, y: 2 };
const OPT: Option<u8> = Some(3);
fn m3(x: Option<u32>) -> u8 { match x { Some(TOP) => 1, Some(0) => 2, _ => 3 } }
fn m4(e: E) -> u8 { match e { EB => 1, E::B(_) => 2, E::A => 3 } }
fn m5(s: &str) -> u8 { match s { ER => 1, _ => 2 } }
fn m6(t: (u8, u8)) -> u8 { match t { TUP => 1, (1, _) => 2, _ => 3 } }
fn m7(p: P) -> u8 { match p { PO => 1, P { x: 1, .. } => 2, _ => 3 } }
fn m8(o: Option<u8>) -> u8 { match o { OPT => 1, Some(_) => 2, None => 3 } }
fn m9(r: &u32) -> u8 { match r { &TOP => 1, _ => 2 } }
fn main() {
    println!("{} {} {}", m3(Some(5)), m3(Some(0)), m3(None));
    println!("{} {} {}", m4(E::B(1)), m4(E::B(2)), m4(E::A));
    println!("{} {}", m5("hi"), m5("x"));
    println!("{} {} {}", m6((1, 2)), m6((1, 3)), m6((0, 0)));
    println!("{} {} {}", m7(P { x: 1, y: 2 }), m7(P { x: 1, y: 3 }), m7(P { x: 0, y: 2 }));
    println!("{} {} {}", m8(Some(3)), m8(Some(4)), m8(None));
    println!("{} {}", m9(&5), m9(&6));
}
