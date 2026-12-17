use std::fmt;
struct P { x: i32, y: i32 }
impl fmt::Display for P {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if f.alternate() { write!(f, "P[{} {}]", self.x, self.y) } else { write!(f, "({}, {})", self.x, self.y) }
    }
}
struct Padded(&'static str);
impl fmt::Display for Padded {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.pad(self.0) }
}
struct Hexy(u32);
impl fmt::Debug for Hexy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("Hexy").field("v", &format_args!("{:#x}", self.0)).finish()
    }
}
struct L(Vec<i32>);
impl fmt::Debug for L {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.debug_list().entries(self.0.iter()).finish() }
}
struct M;
impl fmt::Debug for M {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.debug_map().entry(&"k", &1).entry(&2, &"v").finish() }
}
struct T;
impl fmt::Debug for T {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.debug_tuple("T").field(&1).field(&"x").finish() }
}
fn main() {
    let p = P { x: 1, y: 2 };
    println!("{} {:#} [{:>10}]", p, p, p);
    println!("[{:>6}] [{:<6}] [{:^6}] [{:.2}]", Padded("ab"), Padded("ab"), Padded("ab"), Padded("abcd"));
    println!("{:?} {:#?}", Hexy(255), Hexy(16));
    println!("{:?} {:#?}", L(vec![1, 2]), L(vec![]));
    println!("{:?} {:#?}", M, M);
    println!("{:?} {:#?}", T, T);
    println!("{}", p.to_string() + "!");
}
