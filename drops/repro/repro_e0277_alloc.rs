// Moves out of Box contents: remaining parts dropped and the allocation freed (counted by a global allocator).
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Counting;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);
static FREES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { ALLOCS.fetch_add(1, Ordering::SeqCst); System.alloc(l) }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { FREES.fetch_add(1, Ordering::SeqCst); System.dealloc(p, l) }
}
#[global_allocator]
static GA: Counting = Counting;
fn live() -> usize { ALLOCS.load(Ordering::SeqCst) - FREES.load(Ordering::SeqCst) }
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P { a: E, b: E, c: (E, E) }
fn cond(b: bool) -> bool { std::hint::black_box(b) }
fn take(e: E) { println!("take E{}", e.0); }
fn case1() {
    {
        let b = Box::new(E(1));
        let inner = *b;
        println!("moved {}", inner.0);
    }
    println!("leak1 {}", live() - BASE.load(Ordering::SeqCst));
}
fn case2() {
    {
        let mut b = Box::new(E(2));
        let inner = *b;
        *b = E(3);
        println!("reinit {} {}", inner.0, b.0);
    }
    println!("leak2 {}", live() - BASE.load(Ordering::SeqCst));
}
fn case3() {
    {
        let bp = Box::new(P { a: E(10), b: E(11), c: (E(12), E(13)) });
        take(bp.b);
        println!("partial");
    }
    println!("leak3 {}", live() - BASE.load(Ordering::SeqCst));
}
fn case4() {
    {
        let mut bp = Box::new(P { a: E(20), b: E(21), c: (E(22), E(23)) });
        take(bp.c.0);
        bp.c.0 = E(24);
        println!("partial reinit");
    }
    println!("leak4 {}", live() - BASE.load(Ordering::SeqCst));
}
fn main() {
    let base = live();
    BASE.store(base, Ordering::SeqCst);
    case1();
    case2();
    case3();
    case4();
}
