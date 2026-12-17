struct E(u64);
fn main() {
    for i in 0..3 { let b = Box::new(E(i)); let inner = *b; println!("{}", inner.0); }
}
