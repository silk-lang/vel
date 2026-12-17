fn f<'a>(x: &'a u8) -> impl Fn() -> u8 + 'a { move || *x }
fn g(x: &u8) -> impl Fn() -> u8 + '_ { move || *x }
fn h<T: Copy>(x: T) -> impl Fn() -> T { move || x }
fn i(v: &[u8]) -> impl Fn() -> usize { let n = v.len(); move || n }
fn j(v: &Vec<u8>) -> impl std::fmt::Debug { v.clone() }
fn k<'a>(v: &'a Vec<u8>) -> Box<dyn Fn() -> usize + 'a> { Box::new(move || v.len()) }
fn l(v: &Vec<u8>) -> impl Iterator<Item = u8> + '_ { v.iter().copied() }
fn m(v: &Vec<u8>) -> impl Iterator<Item = &u8> { v.iter() }
fn main() { let x = 1u8; f(&x)(); g(&x)(); h(&x)(); i(&[1])(); j(&vec![1]); k(&vec![1])(); l(&vec![1]).count(); m(&vec![1]).count(); }
