fn need<T: 'static>(_: T) {}
fn f<'a>(v: &'a u8) { need(v) }
fn main() {}
