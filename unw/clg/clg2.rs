use std::fmt::Debug;
// Generic closure via trait default method, impl generics, const generics, nested closures, FnMut/FnOnce.
trait Show { fn name() -> String; fn mk(&self) -> Box<dyn Fn() -> String> where Self: Sized { Box::new(|| Self::name()) } }
struct A; struct B;
impl Show for A { fn name() -> String { "A".into() } }
impl Show for B { fn name() -> String { "B".into() } }
struct W<T>(T);
impl<T: Default + Debug> W<T> {
    fn mk<U: Default + Debug>() -> impl Fn() -> String { || format!("{:?} {:?}", T::default(), U::default()) }
}
fn arr<const N: usize>() -> impl Fn() -> usize { || N * 10 }
fn nested<T: Default + Debug>() -> impl Fn() -> String { || { let g = || format!("{:?}", T::default()); g() } }
fn mutc<T: Default + Debug + Clone>() -> impl FnMut() -> String { let mut n = 0; move || { n += 1; format!("{} {:?}", n, T::default()) } }
fn once<T: Default + Debug>() -> impl FnOnce() -> String { || format!("{:?}", T::default()) }
fn size<T>() -> impl Fn() -> usize { || std::mem::size_of::<T>() }
fn call(f: &dyn Fn() -> String) -> String { f() }
fn fptr<T: Default + Debug>() -> fn() -> String { || format!("{:?}", T::default()) }
fn main() {
    println!("{} {}", A.mk()(), B.mk()());
    println!("{} | {}", W::<u8>::mk::<String>()(), W::<bool>::mk::<i64>()());
    println!("{} {}", arr::<1>()(), arr::<7>()());
    println!("{} {}", call(&nested::<u32>()), call(&nested::<Vec<u8>>()));
    let mut m1 = mutc::<u8>(); let mut m2 = mutc::<String>();
    println!("{} {} {} {}", m1(), m2(), m1(), m2());
    println!("{} {}", once::<char>()(), once::<Option<u8>>()());
    println!("{} {} {}", size::<u8>()(), size::<u64>()(), size::<[u32; 5]>()());
    println!("{} {}", fptr::<i8>()(), fptr::<&str>()());
    let fs: Vec<Box<dyn Fn() -> usize>> = vec![Box::new(size::<u16>()), Box::new(size::<u128>())];
    for f in &fs { print!("{} ", f()); }
    println!();
}
