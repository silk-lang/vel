fn main() {
    let c = vec![0; 3];
    println!("{:?}", c.iter().rposition(|&x| x == -1));
}
