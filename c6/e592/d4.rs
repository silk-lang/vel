struct S;
impl S { fn f() {} const C: u8 = 0; }
impl S { const C: u8 = 1; fn g() {} }
fn main() {}
