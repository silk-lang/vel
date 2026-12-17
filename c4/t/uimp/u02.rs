trait T { fn f(&self) -> i32; }
struct S;
unsafe impl T for S { fn f(&self) -> i32 { 1 } }
fn main() { println!("{}", S.f()); }
