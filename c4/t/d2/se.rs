use std::sync::mpsc::{self, SendError, TrySendError};
struct NoDbg;
fn main() {
    println!("{:?}", SendError(5));
    println!("{:?} {:?}", TrySendError::Full(1), TrySendError::Disconnected(NoDbg));
    let e: Box<dyn std::error::Error> = Box::new(SendError(NoDbg)); println!("{}", e);
    let e2: Box<dyn std::error::Error> = Box::new(TrySendError::Full(NoDbg)); println!("{}", e2);
    let (tx, rx) = mpsc::channel::<NoDbg>(); drop(rx); println!("{:?}", tx.send(NoDbg).unwrap_err());
    let (stx, srx) = mpsc::sync_channel::<NoDbg>(0); drop(srx); println!("{:?}", stx.try_send(NoDbg).unwrap_err());
}
