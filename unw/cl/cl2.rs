fn main() {
    let x = 5u8;
    let c = move || x + 1;
    let d = c.clone();
    println!("{} {}", c(), d());
    let y = 9u64;
    let e = move || y * 2;
    let f = Clone::clone(&e);
    println!("{} {}", e(), f());
}
