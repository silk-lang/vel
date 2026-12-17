trait T { type X; const C: u8; } struct S; impl T for S { const C: u8 = 1; } fn main() {}
