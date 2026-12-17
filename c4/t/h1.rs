trait T { const N: u32 = 5; const S: &'static str = "anon"; fn n(&self) -> u32 { Self::N } fn s(&self) -> &'static str { Self::S } }
struct X;
impl T for X {}
fn gen<U: T>() -> (u32, &'static str) { (U::N, U::S) }
fn main() {
    println!("{} {}", X::N, X::S);
    println!("{} {}", <X as T>::N, <X as T>::S);
    println!("{} {}", X.n(), X.s());
    println!("{:?}", gen::<X>());
}
