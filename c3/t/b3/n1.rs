struct Reg { hooks: Vec<Box<dyn Fn(u32) -> u32>> }
fn main() { let k = 7u32; let mut r = Reg { hooks: Vec::new() }; r.hooks.push(Box::new(|y| y + k)); println!("{}", (r.hooks[0])(1)); }
