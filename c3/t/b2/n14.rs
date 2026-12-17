struct Doc<'a> { words: Vec<&'a str> }
impl<'a> Doc<'a> { fn add(&mut self, w: &'a str) { self.words.push(w); } }
fn main() { let mut t = String::from("a"); let mut d = Doc { words: vec![] }; d.add(&t); t.push('b'); println!("{}", d.words.len()); }
