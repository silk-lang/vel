trait Tr<X> { fn f(&self) -> u32; }
struct A;
impl<T: Clone> Tr<T> for A where T: Copy, u8: From<T> { fn f(&self) -> u32 { 1 } }
impl Tr<String> for A { fn f(&self) -> u32 { 2 } }
fn pick<X>(_: &impl Tr<X>) -> std::marker::PhantomData<X> { std::marker::PhantomData }
fn main() {
    let a = A;
    let p: std::marker::PhantomData<u8> = pick(&a);
    let _ = p;
    println!("{}", <A as Tr<u8>>::f(&a));
    println!("{}", <A as Tr<String>>::f(&a));
}
