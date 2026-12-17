fn main() {
    let b = b"hello\n\x00\xff";
    println!("{:?}", b);
    println!("{:?}", &b[..]);
    let bs: &[u8] = b"abc";
    println!("{}", bs.is_ascii());
    println!("{:?}", bs.to_ascii_uppercase());
    println!("{:?}", b'a');
    println!("{}", b'\n');
    let raw = r#"raw "string" \n"#;
    println!("{} {:?}", raw, raw);
    let multi = "line one \
                 line two";
    println!("{}", multi);
    let s = String::from("é");
    println!("{:?}", s.as_bytes());
    println!("{:?}", s.into_bytes());
    let cs = ['h', 'i'];
    println!("{}", cs.iter().collect::<String>());
    println!("{}", String::from_iter(['a', 'b']));
    let x: Box<str> = "boxed".into();
    println!("{} {}", x, x.len());
    let st: &'static str = Box::leak(String::from("leaked").into_boxed_str());
    println!("{}", st);
    let c = std::borrow::Cow::from("cow");
    println!("{}", c);
    let mut owned: std::borrow::Cow<str> = std::borrow::Cow::Borrowed("x");
    owned.to_mut().push('y');
    println!("{:?}", owned);
    println!("{}", "abc".char_indices().rev().map(|(i, c)| format!("{i}{c}")).collect::<Vec<_>>().join(""));
    println!("{:?}", "a\u{301}".chars().count());
    println!("{:?}", "tschüß".escape_default().to_string());
    println!("{}", "tab\t".escape_debug());
    println!("{}", 'é'.escape_unicode());
}
