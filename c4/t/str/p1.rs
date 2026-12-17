fn main() {
    let s = "a,b,,c,";
    println!("{:?}", s.split_terminator(',').collect::<Vec<_>>());
    println!("{:?}", s.split_terminator(',').rev().collect::<Vec<_>>());
    println!("{:?}", "".split_terminator(',').collect::<Vec<_>>());
    println!("{:?}", ",".split_terminator(',').collect::<Vec<_>>());
    println!("{:?}", s.rsplitn(2, ',').collect::<Vec<_>>());
    println!("{:?}", s.rsplitn(10, ',').collect::<Vec<_>>());
    println!("{:?}", s.rsplitn(0, ',').collect::<Vec<_>>());
    println!("{:?}", "a b c".rsplitn(1, ' ').collect::<Vec<_>>());
    println!("{:?}", "a--b--c".rsplitn(2, "--").collect::<Vec<_>>());
    println!("{:?}", "a,b;c".split_inclusive(|c| c == ',' || c == ';').collect::<Vec<_>>());
    println!("{:?}", "a\nb\n".split_inclusive('\n').collect::<Vec<_>>());
    println!("{:?}", "".split_inclusive('\n').collect::<Vec<_>>());
    println!("{:?}", "\n\n".split_inclusive('\n').collect::<Vec<_>>());
    println!("{:?}", "Mary had a lamb".matches('a').count());
    println!("{:?}", "abcabc".match_indices("bc").collect::<Vec<_>>());
    println!("{:?}", "abcabc".match_indices('c').rev().collect::<Vec<_>>());
    println!("{:?}", "a1b22c".matches(char::is_numeric).collect::<Vec<_>>());
    println!("{:?}", "aaa".matches("aa").collect::<Vec<_>>());
    println!("{:?}", "xyx".matches('x').rev().collect::<Vec<_>>());
    println!("{:?}", "tschüß".escape_default().to_string());
    println!("{}", "tab\t\"q\" 'x' \u{301}a\u{301}\0".escape_debug());
    println!("{}", "é\n".escape_unicode());
    let mut e = "ab\n".escape_default();
    println!("{:?} {}", e.next(), e);
    println!("{}", "ab".escape_debug().count());
    let words: Vec<String> = "x=1;y=2".split_terminator(';').map(|kv| kv.replace("=", ":")).collect();
    println!("{:?}", words);
    more();
}
fn more() {
    println!("{:?}", "a\nb\nc".split_inclusive('\n').rev().collect::<Vec<_>>());
    println!("{:?}", "a\nb\n".split_inclusive('\n').rev().collect::<Vec<_>>());
    println!("{:?}", "\n".split_inclusive('\n').rev().collect::<Vec<_>>());
    println!("{:?}", "".split_inclusive('\n').rev().collect::<Vec<_>>());
    let mut it = "x,y,z".split_inclusive(',');
    println!("{:?} {:?} {:?} {:?}", it.next(), it.next_back(), it.next(), it.next_back());
}
