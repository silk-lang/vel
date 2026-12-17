struct W<T>(T); struct M; impl<T: Copy> W<T> { fn f(&self) {} } impl W<M> { fn f(&self) {} }
fn main() {}
