macro_rules! mk {
    ($name:ident, $inner:ident) => {
        pub struct $name<'a> { s: &'a str, cur: Option<$inner> }
        impl<'a> $name<'a> {
            fn get(&mut self) -> usize {
                if let Some(c) = &mut self.cur { c.0 += 1; return c.0; }
                self.s.len()
            }
        }
    };
}
pub struct In(usize);
mk!(Foo, In);
fn main() {
    let mut f = Foo { s: "abc", cur: None };
    println!("{}", f.get());
    f.cur = Some(In(4));
    println!("{}", f.get());
}
