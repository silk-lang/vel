struct H<'a> { c: std::str::Chars<'a>, f: fn(&u8) -> &u8, g: Box<dyn for<'b> Fn(&'b str, &str) -> &'b str> }
type Al<'a> = std::str::Chars<'a>;
fn id(x: &u8) -> &u8 { x }
fn first<'a>(s: &'a str, it: impl Iterator<Item = &'a u8>) -> &str { let _ = it.count(); &s[..1] }
fn chars(s: &str) -> Al { s.chars() }
fn later(a: &str) -> impl Iterator<Item = char> + '_ { a.chars().rev() }
fn pick(f: fn(&u8) -> &u8, v: &u8) -> u8 { *f(v) }
impl<'a> H<'a> { fn rest(&self) -> std::str::Chars { self.c.clone() } }
fn main() {
    let s = String::from("hello");
    let h = H { c: s.chars(), f: id, g: Box::new(|a, _b| a) };
    let bytes = [1u8, 2, 3];
    println!("{}", first(&s, bytes.iter()));
    println!("{}", chars(&s).count());
    println!("{}", later(&s).collect::<String>());
    println!("{}", pick(h.f, &7));
    println!("{}", (h.g)("ab", "cd"));
    println!("{}", h.rest().collect::<String>());
}
