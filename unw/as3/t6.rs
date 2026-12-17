struct W<T>(Vec<T>);
impl<T: Clone> W<T> { fn it<'a>(&'a self) -> impl Iterator<Item = T> + 'a { self.0.iter().cloned() } }
fn sz<T>(t: T) -> usize { std::mem::size_of_val(&t) }
fn g<T: Clone + std::fmt::Debug>(w: &W<T>) { println!("{:?} {}", w.it().last(), sz(w.it())); }
fn main() { let w = W(vec![1u8, 2]); println!("{:?}", w.it().count()); g(&w); g(&W(vec![String::from("a")])); }
