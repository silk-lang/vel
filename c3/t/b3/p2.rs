use std::any::Any;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
struct Reg { hooks: Vec<Box<dyn Fn(u32) -> u32>>, names: HashMap<String, Box<dyn Any>> }
fn type_of<T: 'static>(_: &T) -> std::any::TypeId { std::any::TypeId::of::<T>() }
fn main() {
    let v = vec![1, 2, 3];
    let total = std::thread::scope(|sc| { let h = sc.spawn(|| v.iter().sum::<i32>()); h.join().unwrap() });
    let shared = Arc::new(Mutex::new(0));
    let s2 = Arc::clone(&shared);
    std::thread::spawn(move || { *s2.lock().unwrap() += 1; }).join().unwrap();
    let x = 5; let a: &dyn Any = &x; let d = a.downcast_ref::<i32>().copied();
    let mut r = Reg { hooks: Vec::new(), names: HashMap::new() };
    let k = 7u32; r.hooks.push(Box::new(move |y| y + k)); r.names.insert("n".to_string(), Box::new(3u8));
    let rc = Rc::new(5); let rc2 = rc.clone(); let f: Box<dyn Fn() -> i32> = Box::new(move || *rc2);
    let leaked: &'static mut Vec<u8> = Box::leak(Box::new(vec![1]));
    let res = std::panic::catch_unwind(|| v.len());
    let tid = type_of(&x) == type_of(&3i32);
    println!("{} {} {:?} {} {} {} {} {:?} {}", total, *shared.lock().unwrap(), d, (r.hooks[0])(1), f(), leaked.len(), r.names.len(), res.ok(), tid);
}
