#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash, Default)]
enum Lvl { #[default] Low, Mid(u8), High { p: i32 } }
#[derive(Debug, PartialEq, PartialOrd, Clone, Default)]
struct Rec { a: f64, b: String, c: Option<i32> }
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
struct T3(i8, u8, char);
#[derive(Debug, Default, Clone, PartialEq)]
struct D { x: i32, y: Vec<u8>, z: String, w: (bool, char), o: Option<Box<D>> }
fn main() {
    let mut v = vec![Lvl::High { p: -1 }, Lvl::Mid(5), Lvl::Low, Lvl::Mid(2), Lvl::High { p: -3 }];
    v.sort(); println!("{:?}", v);
    println!("{} {}", Lvl::Low < Lvl::Mid(0), Lvl::Mid(255) < Lvl::High { p: i32::MIN });
    println!("{:?}", Lvl::default());
    let r1 = Rec { a: 1.0, b: "x".into(), c: None };
    let r2 = Rec { a: 1.0, b: "x".into(), c: Some(0) };
    let r3 = Rec { a: f64::NAN, b: "".into(), c: None };
    println!("{:?} {:?} {:?}", r1.partial_cmp(&r2), r3.partial_cmp(&r1), r1 < r2);
    println!("{} {}", r3 == r3, r1.clone() == r1);
    println!("{:?}", Rec::default());
    let mut t = vec![T3(1, 2, 'a'), T3(-1, 9, 'z'), T3(1, 2, 'A'), T3(1, 0, 'q')];
    t.sort(); println!("{:?}", t);
    println!("{:?}", t.iter().max());
    println!("{:?}", (1, "b", 2.0) < (1, "b", 3.0));
    println!("{:?}", (2, 'a').cmp(&(1, 'z')));
    println!("{:?}", [1, 2, 3][..] < [1, 3][..]);
    println!("{:?}", "abc".cmp("abcd"));
    println!("{:?}", Some(1) > None);
    println!("{:?}", Ok::<i32, i32>(5) < Err(0));
    println!("{:?}", D::default());
    let d = D { x: 1, ..Default::default() };
    println!("{:?} {}", d, d == D::default());
    println!("{:?}", (false, true) < (true, false));
    println!("{:?}", std::cmp::max_by_key(T3(0, 0, 'b'), T3(0, 1, 'a'), |t| t.2));
}
