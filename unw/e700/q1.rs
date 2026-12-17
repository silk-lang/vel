fn f(x: &u8) -> impl std::future::Future<Output = u8> { async move { *x } }
fn main() { let x = 1u8; let _ = f(&x); }
