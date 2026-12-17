struct W<'a> { r: &'a str }
fn h<'a>(out: &mut W<'a>, s: &String) { out.r = s; }
fn main() {}
