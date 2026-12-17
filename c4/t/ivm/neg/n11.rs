trait Tw { fn tw(&self); } impl Tw for Vec<String> { fn tw(&self) {} } fn main() { vec![1].tw(); }
