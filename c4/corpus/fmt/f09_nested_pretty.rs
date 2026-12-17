use std::collections::{BTreeMap, BTreeSet, VecDeque};
#[derive(Debug, Clone, PartialEq)]
enum Shape { Circle { r: f64 }, Rect(f64, f64), Empty }
#[derive(Debug)]
struct Scene { shapes: Vec<Shape>, tags: BTreeSet<&'static str>, idx: BTreeMap<u32, Vec<Option<char>>>, q: VecDeque<(i8, bool)> }
fn main() {
    let mut idx = BTreeMap::new();
    idx.insert(2, vec![Some('a'), None]);
    idx.insert(1, vec![]);
    let s = Scene { shapes: vec![Shape::Circle { r: 1.5 }, Shape::Rect(2.0, 0.5), Shape::Empty], tags: ["z", "a"].into_iter().collect(), idx, q: VecDeque::from(vec![(1, true), (-1, false)]) };
    println!("{:?}", s);
    println!("{:#?}", s);
    let b: Box<[u8]> = vec![1, 2].into_boxed_slice();
    println!("{:?} {:?}", b, std::rc::Rc::new(5));
    println!("{:?}", std::cell::RefCell::new(3));
    println!("{:?}", std::cell::Cell::new(3));
    println!("{:?}", ());
    println!("{:?}", ((), ((),), (1, 2.0)));
    println!("{:?}", "x".to_string().as_bytes());
    println!("{:?}", std::cmp::Ordering::Less);
    println!("{:?}", Some(&mut 5));
}
