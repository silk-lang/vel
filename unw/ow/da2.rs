fn main() {
    let mut a = 1;
    let mut b = 2;
    (a, b) = (b, a);
    println!("{} {}", a, b);
    let mut s = [0; 2];
    [s[0], s[1]] = [7, 8];
    struct P { x: i32, y: i32 }
    let (mut x, mut y);
    P { x, y } = P { x: 5, y: 6 };
    (x, _) = (9, 10);
    println!("{:?} {} {}", s, x, y);
}
