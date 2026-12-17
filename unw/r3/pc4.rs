trait Tr { const N: u32; fn f(x: u32) -> u32; fn g(&self) -> u32 { 7 } }
struct A; struct B;
impl Tr for A { const N: u32 = 1; fn f(x: u32) -> u32 { x + 10 } }
impl Tr for B { const N: u32 = 100; fn f(x: u32) -> u32 { x + 20 } fn g(&self) -> u32 { 8 } }
fn add<W: Tr>(x: u32) -> u32 { x + W::N }
fn a1(x: u32) -> u32 { x * 2 }
fn b1(x: u32) -> u32 { x * 3 }
static TABLE: [fn(u32) -> u32; 2] = [a1, b1];
const FA: fn(u32) -> u32 = add::<A>;
const FB: fn(u32) -> u32 = add::<B>;
const CL: fn(u8) -> u8 = |x| x + 1;
struct H<W>(std::marker::PhantomData<W>);
impl<W: Tr> H<W> {
  const T: fn(u32) -> u32 = <W as Tr>::f;
  const M: fn(&W) -> u32 = W::g;
  const ARR: [fn(u32) -> u32; 2] = [add::<W>, W::f];
  const NESTED: &'static [(u32, fn(u32) -> u32)] = &[(W::N, add::<W> as fn(u32) -> u32), (2, a1 as fn(u32) -> u32)];
}
fn use_t<W: Tr>(w: &W) -> u32 { (H::<W>::T)(1) + (H::<W>::M)(w) + (H::<W>::ARR[0])(1) + (H::<W>::ARR[1])(2) + (H::<W>::NESTED[0].1)(H::<W>::NESTED[0].0) + (H::<W>::NESTED[1].1)(4) }
fn main() {
  println!("{} {} {} {} {}", TABLE[0](2), TABLE[1](2), FA(1), FB(1), CL(4));
  println!("{} {}", use_t(&A), use_t(&B));
  let v: Vec<fn(u32) -> u32> = vec![H::<A>::T, H::<B>::T, H::<A>::ARR[0]];
  println!("{:?}", v.iter().map(|f| f(0)).collect::<Vec<_>>());
}
