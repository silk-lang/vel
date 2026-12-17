use std::sync::Arc;
fn need<T: std::panic::RefUnwindSafe>(_t: &T) {}
fn main() {
    let p = Arc::new(3u8);
    need(&p);
    let c = move || p.len_hint();
    need(&c);
}
trait H { fn len_hint(&self) -> usize { 0 } }
impl<T> H for T {}
