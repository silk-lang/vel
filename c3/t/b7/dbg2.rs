fn main() {
    let mut n = 0u32; let mut h = 0u64;
    for cp in 0u32..=0x10FFFF { if let Some(c) = char::from_u32(cp) { let s = format!("{:?}", c); if s.starts_with("'\\u{") { n += 1; h = h.wrapping_mul(31).wrapping_add(cp as u64); } } }
    println!("{} {}", n, h);
    let all: String = (0x80u32..0x3000).filter_map(char::from_u32).collect();
    let d = format!("{:?}", all); println!("{} {}", d.len(), d.split("\\u{").count() - 1);
    println!("{:?} {:?}", 'é'.escape_debug().to_string(), '\u{e000}'.escape_debug().to_string());
}
