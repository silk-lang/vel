use std::fmt::Debug;
struct S<T: ?Sized> { tag: u16, v: T }
fn main() {
    let d: &S<dyn Debug> = &S { tag: 2, v: 7u8 };
    println!("{}", d.tag);
    println!("{:?}", &d.v);
    let e: &S<dyn Debug> = &S { tag: 3, v: 9u64 };
    println!("{} {:?}", e.tag, &e.v);
}
