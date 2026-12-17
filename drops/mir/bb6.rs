struct E(u8);

fn take(e: E) { println!("take E{}", e.0); }
fn main() {
    {
        let b = Box::new(E(40));
        if std::hint::black_box(true) { take(*b); }
        println!("cond");
    }
}
