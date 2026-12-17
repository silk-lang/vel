fn f<'a>(x: &'a u8) -> impl Copy + 'static { *x }
fn g(x: &u8) -> impl Fn() -> u8 { let y = *x; move || y }
fn h(x: &mut Vec<u8>) -> impl FnOnce() -> usize { let n = x.len(); x.push(1); move || n }
fn main() { f(&1); g(&1)(); h(&mut vec![])(); }
