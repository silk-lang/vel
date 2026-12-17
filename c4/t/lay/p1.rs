trait Tr<'a> { type A; fn mk(self) -> Self::A; }
impl<'a> Tr<'a> for &'a str { type A = (usize, &'a str); fn mk(self) -> (usize, &'a str) { (self.len(), self) } }
struct M<'a, P: Tr<'a>> { m: P::A }
struct W<I> { i: I }
fn mk<'a, P: Tr<'a>>(p: P) -> M<'a, P> { M { m: p.mk() } }
fn main() {
    let w = W { i: mk("xyz") };
    let r = &w;
    println!("{}", r.i.m.0);
}
