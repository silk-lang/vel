struct E(u8);
fn take(e: E) {}
fn main() {
    let b = Box::new(E(2));
    let x = b.0;
    let c = Box::new(E(40));
    if std::hint::black_box(true) { take(*c); }
}
