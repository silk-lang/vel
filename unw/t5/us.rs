#[derive(Debug, PartialEq, Clone, Copy)]
struct U;
struct P(i32, U);
fn main() {
    let a;
    (U, a) = (U, 3);
    let b;
    P(b, U) = P(4, U);
    let (mut x, mut y) = (0, 0);
    [x, .., y] = [1, 2, 3];
    (x, y) = (y, x);
    println!("{} {} {} {}", a, b, x, y);
}
