struct H { cbs: Vec<Box<dyn Fn(i32) -> i32>> }
impl H { fn add(&mut self, f: Box<dyn Fn(i32) -> i32>) { self.cbs.push(f); } }
fn mk(k: i32) -> Box<dyn Fn(i32) -> i32> { Box::new(move |x| x + k) }
fn main() {
    let mut h = H { cbs: Vec::new() };
    let k = 10;
    h.add(mk(k));
    h.add(Box::new(move |x| x * k));
    let mut t = 0;
    for c in &h.cbs { t += c(2); }
    println!("{}", t);
}
