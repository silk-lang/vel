trait A { fn d(&self) -> i32 { 1 } }
trait B { fn d(&self) -> i32 { 2 } }
impl<T> A for T {}
impl<T> B for T {}
fn main() { println!("{}", 1.d()); }
