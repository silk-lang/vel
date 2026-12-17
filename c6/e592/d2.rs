struct W<T>(T);
impl<T: Copy> W<T> { fn f(&self) {} }
impl W<Vec<u8>> { fn f(&self) {} }
fn main() {}
