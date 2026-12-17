struct W<T>(T); fn f<I: IntoIterator>(i: I) -> W<I::IntoIter> { W(i.into_iter()) } fn main() { let mut it = f(0..5); println!("{}", it.0.next().unwrap() * 2); }
