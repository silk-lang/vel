fn g<T>(t: T) -> T { let c = |x: T| -> T { x }; c(t) }
fn main() { g(1); }
