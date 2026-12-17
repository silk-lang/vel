fn main() {
    let s = "a,b,,c,";
    println!("{:?}", "abcabc".match_indices("bc").collect::<Vec<_>>());
}
