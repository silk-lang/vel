struct Node { elem: i32, next: Option<Box<Node>> }
struct List { head: Option<Box<Node>> }
impl List {
    fn push(&mut self, e: i32) { let n = Box::new(Node { elem: e, next: self.head.take() }); self.head = Some(n); }
    fn pop(&mut self) -> Option<i32> { self.head.take().map(|node| { self.head = node.next; node.elem }) }
}
struct S { a: String, b: String }
fn main() {
    let mut l = List { head: None }; l.push(1); l.push(2);
    println!("{:?} {:?} {:?}", l.pop(), l.pop(), l.pop());
    let bs = Box::new(S { a: "x".to_string(), b: "y".to_string() });
    let a = bs.a; let b = bs.b;
    println!("{} {}", a, b);
}
