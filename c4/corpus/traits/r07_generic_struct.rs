use std::fmt::Display;
#[derive(Debug, Clone, PartialEq)]
struct Pair<T> { a: T, b: T }
impl<T: PartialOrd + Display + Copy> Pair<T> { fn largest(&self) -> T { if self.a > self.b { self.a } else { self.b } } }
impl Pair<f64> { fn dist(&self) -> f64 { (self.a - self.b).abs() } }
struct Matrix<const R: usize, const C: usize> { d: [[i32; C]; R] }
impl<const R: usize, const C: usize> Matrix<R, C> {
    fn transpose(&self) -> Matrix<C, R> { let mut d = [[0; R]; C]; for r in 0..R { for c in 0..C { d[c][r] = self.d[r][c]; } } Matrix { d } }
}
fn sum_arr<const N: usize>(a: [i32; N]) -> i32 { a.iter().sum::<i32>() + N as i32 }
enum Tree<T> { Leaf(T), Node(Box<Tree<T>>, Box<Tree<T>>) }
impl<T: Copy + std::ops::Add<Output = T>> Tree<T> { fn sum(&self) -> T { match self { Tree::Leaf(v) => *v, Tree::Node(l, r) => l.sum() + r.sum() } } }
struct Wrapper<T>(T);
impl<T: std::fmt::Debug> std::fmt::Display for Wrapper<T> { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "[{:?}]", self.0) } }
fn main() {
    let p = Pair { a: 3, b: 7 }; println!("{}", p.largest());
    let q = Pair { a: 1.5, b: -2.0 }; println!("{} {}", q.largest(), q.dist());
    let m = Matrix { d: [[1, 2, 3], [4, 5, 6]] }; let t = m.transpose(); println!("{:?}", t.d);
    println!("{} {}", sum_arr([1, 2, 3]), sum_arr([]));
    let tr = Tree::Node(Box::new(Tree::Leaf(1)), Box::new(Tree::Node(Box::new(Tree::Leaf(2)), Box::new(Tree::Leaf(3)))));
    println!("{}", tr.sum());
    println!("{} {}", Wrapper(vec![1]), Wrapper("s"));
    println!("{:?}", Pair { a: "x", b: "y" }.clone());
}
