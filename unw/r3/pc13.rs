const CL: fn(u8) -> u8 = |x| x + 1;
const CLS: [fn(u32) -> u32; 2] = [|x| x * 5, |x| x + 7];
static SCL: fn(u32) -> u32 = |x| x - 1;
trait Tr { fn f(x: u32) -> u32; }
struct A; struct B;
impl Tr for A { fn f(x: u32) -> u32 { x + 10 } }
impl Tr for B { fn f(x: u32) -> u32 { x + 20 } }
struct H<W>(std::marker::PhantomData<W>);
impl<W: Tr> H<W> { const T: fn(u32) -> u32 = <W as Tr>::f; const C: fn(u32) -> u32 = |x| x * 9; }
fn gen<W: Tr>(x: u32) -> u32 { H::<W>::T(x) + (H::<W>::C)(x) + { H::<W>::T }(1) }
fn takes(f: fn(u8) -> u8) -> u8 { f(10) }
fn main() {
  let a = CL; println!("{} {} {}", a(1), CL(2), takes(CL));
  println!("{} {} {}", CLS[0](2), CLS[1](2), SCL(9));
  println!("{} {}", gen::<A>(1), gen::<B>(2));
  let fs = [H::<A>::T, H::<B>::T, H::<A>::C];
  println!("{:?}", fs.iter().map(|f| f(3)).collect::<Vec<_>>());
}
