struct S; impl PartialEq for S { fn ne(&self, _: &S) -> bool { false } } fn main() {}
