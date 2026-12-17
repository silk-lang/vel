fn main() {
    let s = "héllo wörld 😀!";
    println!("{} {}", s.len(), s.chars().count());
    for (i, c) in s.char_indices().filter(|(_, c)| !c.is_ascii()) { println!("{} {} {}", i, c, c.len_utf8()); }
    println!("{:?}", s.bytes().take(4).collect::<Vec<_>>());
    println!("{:?}", s.chars().rev().collect::<String>());
    println!("{:?}", s.char_indices().nth(2));
    println!("{}", s.is_char_boundary(2));
    println!("{:?}", s.get(0..2));
    println!("{:?}", s.get(0..3));
    println!("{}", &s[7..]);
    let c = 'ß';
    println!("{} {}", c.to_uppercase(), c.to_lowercase());
    println!("{}", "ß".to_uppercase());
    println!("{}", "İ".to_lowercase().len());
    println!("{}", "ΣΑΣ".to_lowercase());
    println!("{}", 'ǅ'.to_uppercase().collect::<String>());
    println!("{:?}", 'ﬁ'.to_uppercase().collect::<Vec<char>>());
    println!("{} {} {}", 'a'.is_alphabetic(), '9'.is_numeric(), ' '.is_whitespace());
    println!("{} {}", '\u{a0}'.is_whitespace(), 'é'.is_lowercase());
    println!("{} {}", 'Z'.is_ascii_uppercase(), 'z'.to_ascii_uppercase());
    println!("{}", "Hello".to_ascii_lowercase());
    println!("{}", "hello".eq_ignore_ascii_case("HeLLo"));
    println!("{}", char::MAX as u32);
    println!("{:?}", ('a'..='e').collect::<String>());
    println!("{:?}", ('a'..'e').rev().step_by(2).collect::<Vec<_>>());
    println!("{}", 'a' < 'b');
    println!("{}", std::char::from_u32(65).unwrap());
    let mut buf = [0u8; 4];
    println!("{:?}", '€'.encode_utf8(&mut buf).as_bytes());
    println!("{}", 'x'.is_alphanumeric());
}
