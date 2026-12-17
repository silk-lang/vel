fn f<'a, 'b: 'a>(x: &'a u8, y: &'b u8) -> &'a u8 { let _ = x; y }
fn g<'a, 'b>(x: &'a u8, y: &'b u8) -> &'a u8 where 'b: 'a { let _ = x; y }
fn main() {}
