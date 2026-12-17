use std::pin::pin;
fn main() {
    let q = core::pin::pin!(7);
    let r = std::pin::pin!(8);
    let s = pin!(9);
    println!("{} {} {}", *q, *r, *s);
}
