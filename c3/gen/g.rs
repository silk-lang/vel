fn ranges(f: impl Fn(char) -> bool) -> Vec<(u32, u32)> {
    let mut v: Vec<(u32, u32)> = Vec::new();
    for cp in 0x80u32..=0x10FFFF {
        if let Some(c) = char::from_u32(cp) {
            if f(c) {
                if let Some(l) = v.last_mut() { if l.1 + 1 == cp || (l.1 == 0xD7FF && cp == 0xE000) { l.1 = cp; continue; } }
                v.push((cp, cp));
            }
        }
    }
    v
}
fn main() {
    let ch = ranges(|c| format!("{:?}", c).starts_with("'\\u{"));
    let st_first = ranges(|c| format!("{:?}", c.to_string()).starts_with("\"\\u{"));
    let st_mid = ranges(|c| format!("{:?}", format!("a{}", c)).starts_with("\"a\\u{"));
    let ed = ranges(|c| c.escape_debug().to_string().starts_with("\\u{"));
    println!("char {} strfirst {} strmid {} escdbg {}", ch.len(), st_first.len(), st_mid.len(), ed.len());
    println!("same char/strfirst {} char/escdbg {}", ch == st_first, ch == ed);
    // grapheme-extended = escaped in char but not in mid-string
    let mut diff = 0; for cp in 0x80u32..=0x10FFFF { if let Some(c) = char::from_u32(cp) {
        let a = format!("{:?}", c).starts_with("'\\u{"); let b = format!("{:?}", format!("a{}", c)).starts_with("\"a\\u{");
        if b && !a { println!("mid-only {:x}", cp); } if a != b { diff += 1; } } }
    println!("diff {}", diff);
    let mut out = String::new();
    for (n, t) in [("DEBUG_ESCAPE_NONASCII", &st_mid), ("GRAPHEME_EXTEND_PRINTABLE", &ranges(|c| format!("{:?}", c).starts_with("'\\u{") && !format!("{:?}", format!("a{}", c)).starts_with("\"a\\u{")))] {
        out += &format!("{} {}\n", n, t.len());
        let _ = t;
    }
    print!("{}", out);
    std::fs::write("mid.txt", st_mid.iter().map(|(a,b)| format!("{:x} {:x}\n", a, b)).collect::<String>()).unwrap();
    std::fs::write("ge.txt", ranges(|c| format!("{:?}", c).starts_with("'\\u{") && !format!("{:?}", format!("a{}", c)).starts_with("\"a\\u{")).iter().map(|(a,b)| format!("{:x} {:x}\n", a, b)).collect::<String>()).unwrap();
}
