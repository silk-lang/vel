fn main() {
    let s = "tab\there \\ nul\0 bell\x07 é ü \u{1F600} \r end'\"";
    println!("{:?}", s);
    println!("{:?}", 'a');
    println!("{:?}", '\'');
    println!("{:?}", '"');
    println!("{:?}", "\u{7f}\u{80}\u{a0}\u{ad}");
    let v: Vec<&str> = vec!["a", "b\n"];
    println!("{:?}", v);
    println!("{:?}", &v[..]);
    let e: [i32; 0] = [];
    println!("{:?} {:#?}", e, e);
    println!("{:?}", String::from("x\u{200b}y"));
}
