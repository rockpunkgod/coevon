//! Worker threads use this to tell the main loop that a result is ready.
use std::sync::mpsc::{Receiver, Sender, channel};

pub enum Input {
    Line(String),
    /// The window that owns this process is gone.
    Closed,
    Wake,
}

#[derive(Clone)]
pub struct Wake(Sender<Input>);

impl Wake {
    pub fn channel() -> (Sender<Input>, Receiver<Input>, Self) {
        let (tx, rx) = channel();
        (tx.clone(), rx, Self(tx))
    }
    pub fn now(&self) {
        let _ = self.0.send(Input::Wake);
    }
}
