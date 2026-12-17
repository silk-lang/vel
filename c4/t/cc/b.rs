fn main() {
    let a = vec![vec![1, 2], vec![3]];
    println!("{:?}", a.concat());
    let c = [3, -1, 2];
    println!("{:?}", c.iter().rposition(|&x| x == -1));
}
