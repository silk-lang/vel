trait Mk { fn it(&self) -> impl Iterator<Item = u8>; }
struct A(u8);
impl Mk for A { fn it(&self) -> impl Iterator<Item = u8> { let n = self.0; (0..n).map(move |x| x + n) } }
fn sz<T>(t: T) -> usize { std::mem::size_of_val(&t) }
fn main() { let a = A(3); println!("{}", sz(a.it())); println!("{}", a.it().map(|x| x as u32).sum::<u32>()); }
