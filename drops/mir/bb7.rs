struct E(u8);
fn main() {
    {
        let mut b = Box::new(E(2));
        let inner = *b;
        *b = E(3);
    }
    if std::hint::black_box(true) { }
}
