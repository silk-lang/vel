struct H { cbs: Vec<Box<dyn Fn() -> usize>> }
impl H { fn add(&mut self, f: Box<dyn Fn() -> usize>) { self.cbs.push(f); } }
fn main() { let mut h = H { cbs: Vec::new() }; let s = String::from("a"); h.add(Box::new(|| s.len())); println!("{}", h.cbs.len()); }
