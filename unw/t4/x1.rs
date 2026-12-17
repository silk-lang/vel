fn main() {
    let (.., z) = (1, 2, 11);
    let (a, .., b) = (1, 2, 3, 4);
    let (c, d): (i32, i32);
    c = 5;
    d = 6;
    println!("{} {} {} {} {}", z, a, b, c, d);
}
