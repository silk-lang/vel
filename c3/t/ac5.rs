use std::mem::size_of;
trait Shape { const SIDES: u32; const DOUBLE: u32 = Self::SIDES * 2; const NAME: &'static str = "shape"; }
struct Tri; struct Sq<T>(T);
impl Shape for Tri { const SIDES: u32 = 3; const NAME: &'static str = "tri"; }
impl<T> Shape for Sq<T> { const SIDES: u32 = 4 + size_of::<T>() as u32; }
struct Wrap<T>(T);
impl<T: Shape> Wrap<T> { const TOTAL: u32 = T::SIDES + T::DOUBLE; const ARR: [u32; 2] = [T::SIDES, T::DOUBLE]; fn total(&self) -> u32 { Self::TOTAL } }
const fn twice<T: Shape>() -> u32 { T::SIDES * 2 }
struct Arr<const N: usize>;
impl<const N: usize> Arr<N> { const BYTES: [u8; N] = [7; N]; const LEN: usize = N + 1; }
#[derive(Debug, Clone, Copy, PartialEq)] struct P { a: u16, b: i8 }
struct Q<T>(T);
impl<T> Q<T> { const PT: P = P { a: size_of::<T>() as u16, b: -1 }; const OPT: Option<u8> = if size_of::<T>() > 2 { Some(9) } else { None }; }
fn show<T: Shape>() { println!("{} {} {} {}", T::SIDES, T::DOUBLE, T::NAME, Wrap::<T>::TOTAL); }
fn stat<T>() -> &'static P { &Q::<T>::PT }
fn main() {
    show::<Tri>(); show::<Sq<u64>>(); show::<Sq<()>>();
    println!("{:?} {}", Wrap::<Sq<u8>>::ARR, Wrap(Tri).total());
    println!("{:?} {}", Arr::<3>::BYTES, Arr::<5>::LEN);
    println!("{:?} {:?} {:?} {:?}", Q::<u8>::PT, Q::<u32>::OPT, Q::<u8>::OPT, stat::<u64>());
    const X: u32 = twice::<Tri>();
    println!("{}", X);
    let v: Vec<u32> = (0..3).map(|i| i + Sq::<u16>::SIDES).collect();
    println!("{:?}", v);
}
