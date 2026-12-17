trait T { fn a(&self, x: i32); } struct S; impl T for S { fn a(&self, x: u32) {} } fn main() {}
