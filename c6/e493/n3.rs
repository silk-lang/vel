struct D; impl Drop for D { fn drop(&mut self) {} }
const fn f() { let _d = D; }
fn main() {}
