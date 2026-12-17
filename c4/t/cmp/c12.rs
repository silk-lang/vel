struct W<T>(T); impl<T: PartialEq> PartialEq for W<T> { fn eq(&self, o: &Self) -> bool { self.0 == o.0 } } fn main() { println!("{}", W(1) == W(1)); }
