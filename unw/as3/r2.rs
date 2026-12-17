use std::pin::Pin;
struct G<T>(Option<T>);
fn f<T: Unpin>(mut p: Pin<&mut G<T>>) -> Option<T> { p.0.take() }
fn main() { let mut g = G(Some(3u8)); println!("{:?}", f(Pin::new(&mut g))); }
