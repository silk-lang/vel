trait T { type X; const C: u8; } struct S; impl T for S { type X = u8; } fn main() {}
