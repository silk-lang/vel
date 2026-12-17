// non-async code that mentions async-adjacent names still compiles
fn r#async() -> i32 { 3 }
struct Fut;
impl Fut { fn poll(&self) -> i32 { 4 } }
fn main() { println!("{} {}", r#async(), Fut.poll()); }
