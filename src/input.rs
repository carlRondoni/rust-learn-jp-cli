use std::{
    collections::VecDeque,
    io,
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Line(String),
    End,
    Cancel,
}

pub struct Input {
    events: Receiver<Event>,
    pending: VecDeque<Event>,
}

impl Input {
    pub fn new(events: Receiver<Event>) -> Self {
        Self {
            events,
            pending: VecDeque::new(),
        }
    }

    pub fn listen() -> Self {
        let (sender, events) = mpsc::channel();

        let cancel = sender.clone();
        ctrlc::set_handler(move || {
            let _ = cancel.send(Event::Cancel);
        })
        .unwrap();

        thread::spawn(move || {
            loop {
                let mut line = String::new();
                let event = match io::stdin().read_line(&mut line) {
                    Ok(0) | Err(_) => Event::End,
                    Ok(_) => Event::Line(line),
                };
                let end = event == Event::End;
                if sender.send(event).is_err() || end {
                    break;
                }
            }
        });

        Self::new(events)
    }

    pub fn next_event(&mut self) -> Event {
        self.pending
            .pop_front()
            .unwrap_or_else(|| self.events.recv().unwrap_or(Event::End))
    }

    pub fn pause(&mut self, duration: Duration) -> bool {
        let deadline = Instant::now() + duration;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            match self.events.recv_timeout(remaining) {
                Ok(Event::Cancel) => return true,
                Ok(event) => self.pending.push_back(event),
                Err(_) => return false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_interrupts_the_pause() {
        let (sender, events) = mpsc::channel();
        sender.send(Event::Cancel).unwrap();

        let start = Instant::now();
        assert!(Input::new(events).pause(Duration::from_secs(60)));
        assert!(start.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn keeps_what_arrives_during_the_pause() {
        let (sender, events) = mpsc::channel();
        sender.send(Event::Line("a\n".into())).unwrap();
        sender.send(Event::End).unwrap();
        let mut input = Input::new(events);

        assert!(!input.pause(Duration::from_millis(10)));
        assert_eq!(input.next_event(), Event::Line("a\n".into()));
        assert_eq!(input.next_event(), Event::End);
    }
}
