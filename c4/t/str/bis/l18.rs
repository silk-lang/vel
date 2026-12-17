fn main() {
    let s = "a,b,,c,";
    println!("{:?}", "abcabc".match_indices('c').rev().collect::<Vec<_>>());
}
