#[derive(Clone, Copy)]
struct Pass {
    from: u8,
    generation: u64,
    write: bool,
}

#[derive(Clone, Copy)]
struct Desk {
    id: u8,
    generation: Option<u64>,
}

impl Desk {
    fn issue(self) -> Option<Pass> {
        self.generation.map(|generation| Pass {
            from: self.id,
            generation,
            write: false,
        })
    }

    fn revoke(&mut self) {
        self.generation = self.generation.and_then(|g| g.checked_add(1));
    }

    fn check(self, p: Pass, write: bool) -> &'static str {
        if p.from != self.id {
            "wrong issuer"
        } else if Some(p.generation) != self.generation {
            "expired"
        } else if write && !p.write {
            "read only"
        } else {
            "allow"
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Normal,
    Suspicious,
    First,
    Second,
    Key,
    Review,
    Blackout,
    Quit,
}

use State::*;

pub struct Lab {
    pub state: State,
    desk: Desk,
    pass: Pass,
    fault: bool,
    log: [&'static str; 12],
    count: usize,
}

fn matches(pin: &[u8; 6], reply: &[u8]) -> bool {
    reply.len() == 6
        && pin
            .iter()
            .rev()
            .zip(reply)
            .all(|(&a, &b)| b == if a == b'9' { b'0' } else { a + 1 })
}

impl Lab {
    pub fn new() -> Self {
        let desk = Desk {
            id: 1,
            generation: Some(0),
        };
        Self {
            state: Normal,
            desk,
            pass: desk.issue().unwrap(),
            fault: false,
            log: [""; 12],
            count: 0,
        }
    }

    pub fn history(&self) -> &[&'static str] {
        &self.log[..self.count]
    }

    pub fn prompt(&self) -> &'static str {
        match self.state {
            Normal => "normal> ",
            Suspicious => "suspicious: scan> ",
            First => "protected: pin1> ",
            Second => "protected: pin2> ",
            Key => "restricted: key (present/missing)> ",
            Review => "review: scan/clear> ",
            Blackout | Quit => "",
        }
    }

    fn request(&mut self, p: Pass, write: bool) -> &'static str {
        let result = self.desk.check(p, write);
        if result != "allow" {
            self.state = Suspicious;
        }
        result
    }

    fn verify(&mut self, valid: bool, next: State) -> &'static str {
        if valid {
            self.state = Review;
            "verified; scan required"
        } else {
            self.state = next;
            "rejected"
        }
    }

    pub fn step(&mut self, line: &[u8]) -> &'static str {
        let result = match (self.state, line) {
            (Normal, b"read") => self.request(self.pass, false),
            (Normal, b"write") => self.request(self.pass, true),
            (Normal, b"foreign") => self.request(
                Pass {
                    from: 2,
                    ..self.pass
                },
                false,
            ),
            (Normal, b"revoke") => {
                self.desk.revoke();
                "revoked"
            }
            (Normal, b"rollback") => {
                let saved = self.desk;
                let mut current = saved;
                current.revoke();
                if current.check(self.pass, false) == "expired"
                    && saved.check(self.pass, false) == "allow"
                {
                    "copy: expired; restored: allow"
                } else {
                    "no active pass"
                }
            }
            (Normal, b"fault") => {
                self.fault = true;
                self.state = Suspicious;
                "simulated fault"
            }
            (Normal, b"quit") => {
                self.state = Quit;
                "bye"
            }
            (Suspicious, b"scan") => {
                self.desk.revoke();
                self.state = First;
                "access paused"
            }
            (First, answer) => self.verify(matches(b"731946", answer), Second),
            (Second, answer) => self.verify(matches(b"285019", answer), Key),
            (Key, b"present") => self.verify(true, Blackout),
            (Key, b"missing") => self.verify(false, Blackout),
            (Review, b"clear") => {
                self.fault = false;
                "simulated fault cleared"
            }
            (Review, b"scan") if self.fault => "fault still active",
            (Review, b"scan") => {
                if let Some(pass) = self.desk.issue() {
                    self.pass = pass;
                    self.state = Normal;
                    "new read pass"
                } else {
                    self.state = Blackout;
                    "exhausted"
                }
            }
            _ => "unavailable",
        };
        if self.count == self.log.len() {
            self.log.rotate_left(1);
            self.count -= 1;
        }
        self.log[self.count] = result;
        self.count += 1;
        result
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
