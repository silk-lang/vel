struct W<'a> { r: &'a str }
fn h<'a, 'b>(out: &mut W<'a>, s: &'b str) { out.r = s; }
fn main() {}
