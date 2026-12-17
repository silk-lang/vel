struct S<T>(T);
impl<T> S<T> { const C: u8 = 1; const D: usize = std::mem::size_of::<T>(); const E: usize = Self::D * 2 + Self::C as usize; }
trait Tr { const N: usize; const M: usize = 7; }
impl<T> Tr for Vec<T> { const N: usize = 3 + std::mem::size_of::<T>(); }
impl Tr for u8 { const N: usize = 1; const M: usize = 2; }
fn g<T: Tr>() -> usize { T::N * 10 + T::M }
fn h<T>() -> usize { S::<T>::D + S::<T>::E }
struct W<const K: usize>;
impl<const K: usize> W<K> { const SQ: usize = K * K; }
fn main() {
    println!("{} {} {}", S::<u8>::C, S::<u32>::D, S::<u64>::E);
    println!("{} {}", <Vec<u16> as Tr>::N, <Vec<u16> as Tr>::M);
    println!("{} {} {}", g::<Vec<u64>>(), g::<u8>(), g::<Vec<()>>());
    println!("{} {}", h::<u16>(), h::<[u8; 5]>());
    println!("{}", W::<4>::SQ);
    let a = [0u8; 4];
    println!("{}", a.len());
    match 4usize { S::<u32>::D => println!("four"), _ => println!("other") }
    let s: &'static str = Holder::<u8>::NAME; println!("{}", s);
    println!("{:?}", Holder::<u16>::ARR);
}
struct Holder<T>(T);
impl<T> Holder<T> { const NAME: &'static str = "hi"; const ARR: [u16; 3] = [1, 2, std::mem::size_of::<T>() as u16]; }
