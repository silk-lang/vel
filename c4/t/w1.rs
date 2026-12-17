enum V {}
#[derive(Clone, Copy)] enum E { A, B }
fn f(e: E) -> u8 { match e { E::A => 1, E::B => 2, _ => 3 } }
fn g(x: u8) -> u8 { match x { 0..=9 => 0, 5 => 1, _ => 2 } }
#[allow(unreachable_patterns)]
fn h(x: bool) -> u8 { match x { true => 0, false => 1, _ => 2 } }
fn k(r: Result<u8, std::convert::Infallible>) -> u8 { match r { Ok(v) => v, Err(_) => 0 } }
fn m(o: Option<V>) -> u8 { match o { None => 0, Some(_) => 1 } }
fn n(o: &Option<(u8, bool)>) -> u8 { match o { Some((_, true)) => 0, Some((1, _)) => 1, Some((_, false)) => 2, None => 3, Some(_) => 4 } }
fn main() { println!("{} {} {} {} {} {}", f(E::A), g(3), h(true), k(Ok(1)), m(None), n(&None)); }
