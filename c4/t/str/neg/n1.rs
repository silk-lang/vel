fn main() {
    let v: Vec<&str> = "a,b".rsplitn(2, |c: char| c == ',').collect();
    let n: i32 = "abc".matches('a');
}
