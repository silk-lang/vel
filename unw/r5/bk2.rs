fn mk() -> impl std::future::Future<Output = usize> { let v = vec![1]; async { v.len() } }
fn main() { let _ = mk(); }
