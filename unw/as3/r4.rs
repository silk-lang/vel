use std::pin::Pin;
struct G(Option<u8>);
fn f(mut p: Pin<&mut G>) -> Option<u8> { p.0.take() }
fn main() { let mut g = G(Some(3u8)); println!("{:?}", f(Pin::new(&mut g))); }
