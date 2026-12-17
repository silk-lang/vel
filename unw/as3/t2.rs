trait Mk { fn it(&self) -> impl Iterator<Item = u8>; }
struct A(u8);
impl Mk for A { fn it(&self) -> impl Iterator<Item = u8> { let n = self.0; (0..n).map(move |x| x + n) } }
fn sz<T>(t: T) -> usize { std::mem::size_of_val(&t) }
fn direct<S: Mk>(s: &S) -> (usize, u32) { let it = s.it(); let n = sz(s.it()); (n, it.map(|x| x as u32).sum()) }
fn main() { println!("{:?}", direct(&A(3))); }
