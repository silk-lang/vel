struct S<F: FnMut() -> i32> { f: F } impl<F: FnMut() -> i32> S<F> { fn go(&self) -> i32 { (self.f)() } } fn main() {}
