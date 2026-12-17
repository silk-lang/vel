fn main() {
    println!("{:?} {:?} {:?} {:?} {:?} {:?}", '\0', '\x01', '\x7f', char::MAX, '\u{a0}', '\u{301}');
    println!("{:?}", "a\0b\x01\u{a0}é\u{301}\u{10ffff}z\u{200b}\"'");
    println!("{} {}", '\0'.escape_debug(), "\u{301}x\u{301}".escape_debug());
    println!("{:?}", 'é');
}
