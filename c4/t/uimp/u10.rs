trait T {}
struct S;
unsafe impl T for S {}
unsafe impl Send for S {}
fn main() {}
