unsafe trait T { fn f(&self) -> i32 { 7 } }
struct S;
unsafe impl T for S {}
fn main() { println!("{}", S.f()); }
