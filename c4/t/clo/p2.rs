fn main() {
    let i = |mut x| { x += 1; x * 2 };
    println!("{}", i(3));
    let mut acc = 0;
    let mut add = |x| acc += x;
    add(4);
    add(5);
    println!("{}", acc);
    let v: Vec<i32> = vec![3, 1, 2];
    let tot = v.iter().fold(0, |a, b| a + b);
    println!("{}", tot);
}
