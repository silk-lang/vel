fn main() {
    let s = "a,b,,c,";
    println!("{:?}", "a--b--c".rsplitn(2, "--").collect::<Vec<_>>());
}
