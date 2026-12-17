fn main() {
    println!("{:?}", "abcabc".match_indices('c').rev().collect::<Vec<_>>());
}
