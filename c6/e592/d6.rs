struct W<T>(T);
impl<T> W<T> { fn f(&self) {} fn g(&self) {} }
impl W<u8> { fn f(&self) {} fn g(&self) {} }
fn main() {}
