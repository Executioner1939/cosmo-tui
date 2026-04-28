use std::time::Duration;

use crossterm::event::{Event as CtEvent, EventStream, KeyEvent};
use futures::StreamExt;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::interval;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Event {
    Tick,
    Render,
    Key(KeyEvent),
    Resize(u16, u16),
    Crossterm(CtEvent),
}

pub struct EventLoop {
    rx: mpsc::UnboundedReceiver<Event>,
    _handle: JoinHandle<()>,
}

impl EventLoop {
    pub fn new(tick_rate: Duration, frame_rate: Duration) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let handle = tokio::spawn(async move {
            let mut events = EventStream::new();
            let mut tick = interval(tick_rate);
            let mut frame = interval(frame_rate);
            loop {
                tokio::select! {
                    maybe_event = events.next() => {
                        match maybe_event {
                            Some(Ok(ev)) => {
                                let mapped = match ev {
                                    CtEvent::Key(k) => Event::Key(k),
                                    CtEvent::Resize(w, h) => Event::Resize(w, h),
                                    other => Event::Crossterm(other),
                                };
                                if tx.send(mapped).is_err() {
                                    break;
                                }
                            }
                            Some(Err(err)) => {
                                tracing::warn!(?err, "crossterm event stream error");
                            }
                            None => break,
                        }
                    }
                    _ = tick.tick() => {
                        if tx.send(Event::Tick).is_err() {
                            break;
                        }
                    }
                    _ = frame.tick() => {
                        if tx.send(Event::Render).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        Self { rx, _handle: handle }
    }

    pub async fn next(&mut self) -> Option<Event> {
        self.rx.recv().await
    }
}
