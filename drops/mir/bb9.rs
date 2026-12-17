struct E(u8);
fn take(e: E) {}
fn main() {
    let mut b = Box::new(E(2));
    let inner = *b;
    *b = E(3);
    let c = Box::new(E(40));
    if std::hint::black_box(true) { take(*c); }
}
