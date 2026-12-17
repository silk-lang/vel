trait Tr<X> { fn f(&self) -> u32; }
struct A;
impl<T: Clone> Tr<T> for A where u8: From<T> { fn f(&self) -> u32 { 1 } }
impl Tr<String> for A { fn f(&self) -> u32 { 2 } }
fn main() {
    let a = A;
    println!("{}", a.f());
}
