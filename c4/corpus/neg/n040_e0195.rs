trait T { fn a<'x>(&self, s: &'x str) -> &'x str; } struct S; impl T for S { fn a<'x: 'static>(&self, s: &'x str) -> &'x str { s } } fn main() {}
