struct S;
impl S { fn f() {} }
impl S { fn f(&self) {} }
impl S { fn f(&mut self) {} }
fn main() {}
