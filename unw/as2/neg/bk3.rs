async fn y() {}
fn mk<'a>(v: &'a Vec<u8>) -> impl std::future::Future<Output = usize> + 'static { async move { y().await; v.len() } }
fn main() { let v = vec![1]; let _ = mk(&v); }
