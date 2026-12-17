// ZST Drop types inside std collections and smart pointers.
use std::rc::Rc;
use std::sync::Arc;
use std::collections::{HashMap, VecDeque, BTreeMap};
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
fn main() {
    let mut v = vec![Z, Z, Z, Z];
    v.truncate(3);
    println!("truncated");
    v.retain(|_| false);
    println!("retained {}", v.len());
    v.extend([Z, Z]);
    let d: Vec<Z> = v.drain(..1).collect();
    println!("drained {} {}", d.len(), v.len());
    v.clear();
    println!("cleared");
    let mut it = vec![Z, Z, Z].into_iter();
    it.next();
    println!("partial iter");
    drop(it);
    let r = Rc::new(Z);
    let r2 = r.clone();
    drop(r);
    println!("rc one left");
    drop(r2);
    let a = Arc::new(Z);
    drop(a);
    println!("arc");
    let ob: Option<Box<Z>> = Some(Box::new(Z));
    drop(ob);
    let mut dq = VecDeque::new();
    dq.push_back(Z); dq.push_front(Z);
    dq.pop_back();
    println!("deque");
    drop(dq);
    let mut m = HashMap::new();
    m.insert(1, Z);
    m.insert(1, Z);
    println!("map replaced");
    m.remove(&1);
    println!("map removed");
    let mut bm = BTreeMap::new();
    bm.insert(Z, Z);
    println!("btree");
    drop(bm);
    let cl = vec![Z].clone();
    drop(cl);
    let arr: [Z; 3] = Default::default();
    drop(arr);
    println!("end");
}
impl Default for Z { fn default() -> Self { Z } }
