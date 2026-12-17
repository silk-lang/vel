fn main() {
    let s = "a,b,,c,";
    println!("{:?}", "a\nb\n".split_inclusive('\n').collect::<Vec<_>>());
}
