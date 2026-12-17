fn main() {
    let s = "a,b,,c,";
    println!("{:?}", s.rsplitn(0, ',').collect::<Vec<_>>());
}
