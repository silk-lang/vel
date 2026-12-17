fn f<'a>(v: &'a u8) -> impl Fn() -> u8 + 'static { let x = *v; move || x }
fn g(v: &'static u8) -> impl Sized + 'static { v }
fn h<'a>(v: &'a u8) -> impl Sized + 'a { v }
fn k<'a>(v: &'a u8) -> impl Sized + 'static { let s = v.to_string(); s }
fn m(v: &u8) -> impl Sized { *v }
fn n<'a>(v: &'a Vec<u8>) -> impl Iterator<Item = &'a u8> + 'a { v.iter() }
async fn y() {}
fn p<'a>(v: &'a [u8]) -> impl std::future::Future<Output = usize> + 'static { let n = v.len(); async move { y().await; n } }
fn main() { let x = 3; println!("{} {:?}", f(&x)(), n(&vec![1]).count()); let _ = (g(&4), h(&x), k(&x), m(&x), p(&[1])); }
