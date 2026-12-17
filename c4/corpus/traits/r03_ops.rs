use std::ops::{Add, Sub, Mul, Neg, Index, IndexMut, AddAssign, Not};
use std::cmp::Ordering;
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct V2 { x: f64, y: f64 }
impl Add for V2 { type Output = V2; fn add(self, o: V2) -> V2 { V2 { x: self.x + o.x, y: self.y + o.y } } }
impl Sub for V2 { type Output = V2; fn sub(self, o: V2) -> V2 { V2 { x: self.x - o.x, y: self.y - o.y } } }
impl Mul<f64> for V2 { type Output = V2; fn mul(self, k: f64) -> V2 { V2 { x: self.x * k, y: self.y * k } } }
impl Mul<V2> for f64 { type Output = V2; fn mul(self, v: V2) -> V2 { v * self } }
impl Neg for V2 { type Output = V2; fn neg(self) -> V2 { V2 { x: -self.x, y: -self.y } } }
impl AddAssign for V2 { fn add_assign(&mut self, o: V2) { self.x += o.x; self.y += o.y; } }
impl<'a> Add<&'a V2> for &'a V2 { type Output = V2; fn add(self, o: &V2) -> V2 { *self + *o } }
struct Mat { d: [[i32; 2]; 2] }
impl Index<(usize, usize)> for Mat { type Output = i32; fn index(&self, (r, c): (usize, usize)) -> &i32 { &self.d[r][c] } }
impl IndexMut<(usize, usize)> for Mat { fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut i32 { &mut self.d[r][c] } }
#[derive(Debug, PartialEq, Eq)]
struct Ver(u32, u32);
impl PartialOrd for Ver { fn partial_cmp(&self, o: &Ver) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for Ver { fn cmp(&self, o: &Ver) -> Ordering { self.0.cmp(&o.0).then_with(|| o.1.cmp(&self.1)) } }
#[derive(Debug, Clone, Copy)] struct Flag(bool);
impl Not for Flag { type Output = Flag; fn not(self) -> Flag { Flag(!self.0) } }
fn main() {
    let a = V2 { x: 1.0, y: 2.0 }; let b = V2 { x: 0.5, y: -1.0 };
    let mut c = a + b * 2.0 - -a;
    c += 0.5 * b;
    println!("{:?} {:?} {}", c, &a + &b, a == V2 { x: 1.0, y: 2.0 });
    println!("{:?}", V2::default());
    let mut m = Mat { d: [[1, 2], [3, 4]] };
    m[(0, 1)] += 10;
    println!("{} {}", m[(0, 1)], m[(1, 0)]);
    let mut vs = vec![Ver(1, 2), Ver(0, 9), Ver(1, 5), Ver(1, 2)];
    vs.sort(); println!("{:?}", vs);
    println!("{} {}", Ver(1, 1) > Ver(1, 2), Ver(2, 0).max(Ver(1, 9)).0);
    println!("{:?} {:?}", !Flag(true), Ver(1, 2).partial_cmp(&Ver(1, 2)));
    let mut s = String::from("a"); s += "b"; s = s + "c" + &String::from("d"); println!("{}", s);
}
