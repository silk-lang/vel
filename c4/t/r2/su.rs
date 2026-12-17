trait Tr { type A: ?Sized; }
impl Tr for u8 { type A = [u8]; }
impl Tr for u16 { type A = u16; }
struct M<P: Tr> { n: u8, m: Box<P::A> }
struct T<P: ?Sized> { n: u32, m: P }
struct W<I> { i: I }
fn show<I: std::fmt::Debug>(w: &W<I>) -> String { format!("{:?}", w.i) }
impl<P: Tr> std::fmt::Debug for M<P> where P::A: std::fmt::Debug {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "M({}, {:?})", self.n, &self.m) }
}
fn main() {
    let a = W { i: M::<u8> { n: 1, m: Box::new([1u8, 2]) as Box<[u8]> } };
    let b = W { i: M::<u16> { n: 2, m: Box::new(9u16) } };
    let r = &a;
    let p: *const W<M<u16>> = &b;
    println!("{} {} {}", show(r), show(&b), unsafe { (*p).i.n });
    let bx: Box<W<M<u8>>> = Box::new(W { i: M { n: 3, m: vec![4u8].into_boxed_slice() } });
    println!("{} {}", bx.i.n, std::mem::size_of::<&W<M<u16>>>());
    let t: &T<[u8]> = &T { n: 5, m: [1u8, 2, 3] };
    println!("{} {}", t.m.len(), std::mem::size_of::<&T<[u8]>>());
    let v = vec![W { i: M::<u16> { n: 6, m: Box::new(1) } }];
    for w in &v { println!("{}", show(w)); }
}
