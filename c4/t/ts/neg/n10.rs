mod m { pub trait B { fn d(&self) -> i32 { 2 } } impl<T> B for T {} }
trait A { fn d(&self) -> i32 { 1 } }
impl<T> A for T {}
fn main() { println!("{}", 1.d()); let x: () = 5; }
