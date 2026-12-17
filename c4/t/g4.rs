fn a(s: &mut Option<Vec<i32>>) -> bool { if let None = *s { *s = Some(Vec::new()); } s.is_some() }
fn b(s: &mut Option<Vec<i32>>) -> bool { if s.is_none() { *s = Some(Vec::new()); } s.is_some() }
fn c(s: &mut Option<String>) -> bool { if let None = *s { *s = Some(String::new()); } s.is_some() }
fn d(s: &mut Option<Box<i32>>) -> bool { if let None = *s { *s = Some(Box::new(1)); } s.is_some() }
fn e(s: &mut Option<Vec<i32>>) -> bool { match *s { None => { *s = Some(Vec::new()); } _ => {} } s.is_some() }
fn f(s: &mut Option<Vec<i32>>) -> bool { *s = Some(Vec::new()); s.is_some() }
fn g(mut s: Option<Vec<i32>>) -> bool { if let None = s { s = Some(Vec::new()); } s.is_some() }
fn main() {
    println!("{} {} {} {} {} {} {}", a(&mut None), b(&mut None), c(&mut None), d(&mut None), e(&mut None), f(&mut None), g(None));
}
