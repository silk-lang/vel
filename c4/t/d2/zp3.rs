fn main() {
    let e: [u8; 0] = [];
    let b = e.as_ptr().is_null();
    let r = &e;
    let c = r.as_ptr().is_null();
    println!("{} {}", b, c);
}
