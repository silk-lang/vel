mod inner { #[derive(Clone)] pub struct In(pub usize); pub fn mk(n: usize) -> In { In(n) } }
macro_rules! mk {
    ($name:ident, $ty:ident, $f:ident) => {
        #[derive(Clone)]
        pub struct $name<'a> { s: &'a str, cur: Option<crate::inner::$ty> }
        impl<'a> $name<'a> {
            fn get(&mut self) -> usize {
                if let Some(c) = &mut self.cur { c.0 += 1; return c.0; }
                self.cur = Some(crate::inner::$f(self.s.len()));
                0
            }
        }
    };
}
mk!(Foo, In, mk);
fn main() {
    let mut f = Foo { s: "abc", cur: None };
    println!("{}", f.get());
    println!("{}", f.get());
}
