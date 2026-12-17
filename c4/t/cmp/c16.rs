trait T { fn a(&self); fn b(&self) {} } struct S; impl T for S { fn a(&self) { println!("a"); } } fn main() { S.a(); S.b(); }
