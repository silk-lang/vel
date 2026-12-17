trait Graph { type Node: Copy + std::fmt::Debug; type Edge; fn nodes(&self) -> Vec<Self::Node>; fn edge(&self, a: Self::Node, b: Self::Node) -> Option<Self::Edge>; }
struct G;
impl Graph for G { type Node = u8; type Edge = (u8, u8); fn nodes(&self) -> Vec<u8> { vec![1, 2, 3] } fn edge(&self, a: u8, b: u8) -> Option<(u8, u8)> { if a < b { Some((a, b)) } else { None } } }
fn edges<Gr: Graph>(g: &Gr) -> usize { let ns = g.nodes(); let mut c = 0; for &a in &ns { for &b in &ns { if g.edge(a, b).is_some() { c += 1; } } } c }
trait HasId { const ID: u32; const NAME: &'static str = "anon"; fn id(&self) -> u32 { Self::ID } }
struct X; struct Y;
impl HasId for X { const ID: u32 = 7; }
impl HasId for Y { const ID: u32 = X::ID * 2; const NAME: &'static str = "y"; }
trait Mul2 { fn mul2(self) -> Self; }
impl Mul2 for u8 { fn mul2(self) -> u8 { self.wrapping_mul(2) } }
impl Mul2 for String { fn mul2(self) -> String { self.repeat(2) } }
struct Celsius(f64); struct Fahrenheit(f64);
impl From<Celsius> for Fahrenheit { fn from(c: Celsius) -> Self { Fahrenheit(c.0 * 9.0 / 5.0 + 32.0) } }
fn main() {
    println!("{} {:?}", edges(&G), G.nodes());
    println!("{} {} {} {}", X.id(), Y.id(), X::NAME, <Y as HasId>::NAME);
    println!("{} {}", 200u8.mul2(), "ab".to_string().mul2());
    let f: Fahrenheit = Celsius(100.0).into(); println!("{}", f.0);
    let n: i64 = i64::from(3u8) + i64::try_from(5u64).unwrap(); println!("{}", n);
    let s: String = 'c'.into(); println!("{}", s);
    let v: Vec<u8> = "ab".into(); println!("{:?}", v);
    let o: Option<i32> = 5.into(); println!("{:?}", o);
    let bs: Box<str> = "q".into(); println!("{}", bs);
}
