fn main() {
    let s = "a,b,,c,";
    println!("{}", "tab\t\"q\" 'x' \u{301}a\u{301}\0".escape_debug());
}
