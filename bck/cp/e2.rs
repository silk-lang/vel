struct S; impl S { fn f() {} }
fn main() { match 1u8 { S::f => {}, _ => {} } }
