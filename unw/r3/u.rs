fn need<X: Unpin>() {} fn m<T>() { need::<std::pin::Pin<&mut T>>(); } fn main() {}
