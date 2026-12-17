fn main() {
    let s = "a,b,,c,";
    println!("{:?}", s.split_terminator(',').rev().collect::<Vec<_>>());
}
