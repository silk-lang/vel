fn main() {
    let s = "a,b,,c,";
    println!("{:?}", "\n\n".split_inclusive('\n').collect::<Vec<_>>());
}
