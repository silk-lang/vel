use std::ops::Deref;
struct Name(String);
impl Deref for Name { type Target = String; fn deref(&self) -> &String { &self.0 } }
fn main() {
    println!("{}", "ß".to_uppercase());
    println!("{}", "İ".to_lowercase().len());
    println!("{}", "ΣΑΣ".to_lowercase());
    println!("{}", "ΟΔΟΣ ΟΔΟΣ. Σ ΑΣ'Σ ΑΣ\u{301} Σ1 aΣb".to_lowercase());
    println!("{}", "ABCDEFGHIJKLMNOPQRSTUVWXYZΣ".to_lowercase());
    println!("{}", "Hello, Wörld! ǅ ﬁ".to_uppercase());
    println!("{}", "Hello, WÖRLD! ǅ".to_lowercase());
    println!("{:?}", "".to_uppercase());
    let n = Name("hello".to_string());
    println!("{} {}", n.to_uppercase(), n.starts_with("he"));
    let s = String::from("MiXeD");
    println!("{} {}", s.to_lowercase(), s.as_str().to_uppercase());
    let mut w = vec!["b", "A", "c"];
    w.sort_by_key(|s| s.to_lowercase());
    println!("{:?}", w);
}
