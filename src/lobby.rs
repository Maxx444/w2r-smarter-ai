//! Whether every human in an Arcade lobby runs this very build of the plugin, without the game.
//!
//! One machine decides, the lobby's host (net slot 0). Every plugin keeps telling net slot 0 the
//! fingerprint of its own DLL; whoever is told that is the host. The host answers everyone with the
//! net slots that run the same build as itself. When the match starts, each machine compares the
//! last answer with the human seats, which the game keeps the same on every machine, and the plugin
//! acts only when the two are the same set. A player without the loader, without the plugin or with
//! another build is never in the answer, so the plugin is then off for everyone.
//!
//! The answers travel on the game's reliable, ordered lobby channel. During the start countdown the
//! answer is frozen, so the last one is long delivered when the match begins.

pub const HOST_SLOT: u32 = 0;
const SLOTS: usize = 8;
const FORMAT: u8 = 1;
const HELLO: u8 = 1;
const ANSWER: u8 = 2;
/// How often things are said again, and how long a player is believed without saying it again.
const AGAIN_MS: u64 = 2_000;
const RETRY_MS: u64 = 250;
const SILENT_MS: u64 = 10_000;
/// The answer stays frozen this long after the countdown was last seen, while the match loads.
const THAW_MS: u64 = 5_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    Hello { build: u128 },
    /// Bit n: the human at net slot n runs `build`.
    Answer { build: u128, same: u8 },
}

impl Message {
    pub fn encode(self) -> Vec<u8> {
        let (kind, build) = match self {
            Message::Hello { build } => (HELLO, build),
            Message::Answer { build, .. } => (ANSWER, build),
        };
        let mut out = vec![FORMAT, kind];
        out.extend_from_slice(&build.to_le_bytes());
        if let Message::Answer { same, .. } = self {
            out.push(same);
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Message> {
        let (&[format, kind], rest) = bytes.split_first_chunk::<2>()?;
        let (build, rest) = rest.split_first_chunk::<16>()?;
        let build = u128::from_le_bytes(*build);
        match (format, kind, rest) {
            (FORMAT, HELLO, []) => Some(Message::Hello { build }),
            (FORMAT, ANSWER, &[same]) => Some(Message::Answer { build, same }),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To {
    Host,
    Everyone,
}

#[derive(Clone, Debug)]
pub struct Lobby {
    build: u128,
    inside: bool,
    /// Net slot 0: learned from being greeted as such.
    host: bool,
    /// When the player at a net slot last said it runs this build.
    same: [Option<u64>; SLOTS],
    /// Host: the last answer that went out. Others: the last one that came in, for this build.
    answer: Option<u8>,
    hello_at: u64,
    answer_at: u64,
    frozen_until: u64,
}

impl Lobby {
    pub const fn new(build: u128) -> Lobby {
        Lobby { build, inside: false, host: false, same: [None; SLOTS], answer: None, hello_at: 0, answer_at: 0, frozen_until: 0 }
    }

    pub fn enter(&mut self) {
        *self = Lobby { inside: true, ..Lobby::new(self.build) };
    }

    /// The answer stays: the match may start after the lobby is left.
    pub fn leave(&mut self) {
        self.inside = false;
    }

    pub fn player_left(&mut self, slot: u32) {
        if let Some(s) = self.same.get_mut(slot as usize) {
            *s = None;
        }
    }

    pub fn heard(&mut self, now: u64, from: u32, m: Message) {
        if !self.inside || from as usize >= SLOTS {
            return;
        }
        match m {
            Message::Hello { build } => {
                self.host = true;
                let known = &mut self.same[from as usize];
                if build != self.build {
                    *known = None;
                } else if known.replace(now).is_none() {
                    self.answer_at = now;
                }
            }
            Message::Answer { build, same } => {
                if from == HOST_SLOT && !self.host {
                    self.answer = (build == self.build).then_some(same);
                }
            }
        }
    }

    /// Says what is due. `send` tells whether the message went out.
    pub fn tick(&mut self, now: u64, countdown: bool, mut send: impl FnMut(To, Message) -> bool) {
        if !self.inside {
            return;
        }
        if now >= self.hello_at {
            let sent = send(To::Host, Message::Hello { build: self.build });
            self.hello_at = now + if sent { AGAIN_MS } else { RETRY_MS };
        }
        if !self.host {
            return;
        }
        if countdown {
            self.frozen_until = now + THAW_MS;
        }
        let same = if now < self.frozen_until {
            let Some(frozen) = self.answer else { return };
            frozen
        } else {
            self.same.iter().enumerate().fold(1 << HOST_SLOT, |mask, (slot, at)| match at {
                Some(at) if now.saturating_sub(*at) < SILENT_MS => mask | 1 << slot,
                _ => mask,
            })
        };
        if self.answer != Some(same) && self.answer_at > now + RETRY_MS {
            self.answer_at = now;
        }
        if now >= self.answer_at {
            if send(To::Everyone, Message::Answer { build: self.build, same }) {
                self.answer = Some(same);
                self.answer_at = now + AGAIN_MS;
            } else {
                self.answer_at = now + RETRY_MS;
            }
        }
    }

    /// The net slots that run this build, as the host last said.
    pub fn agreed(&self) -> Option<u8> {
        self.answer
    }
}

/// A fingerprint of the plugin's own file (FNV-1a, 128 bits): enough to tell builds apart.
pub fn fingerprint(bytes: &[u8]) -> u128 {
    bytes.iter().fold(0x6c62_272e_07bb_0142_62b8_2175_6295_c58d, |h, &b| {
        (h ^ u128::from(b)).wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Machines in one lobby: index is the net slot; `None` runs no plugin.
    struct Net {
        now: u64,
        countdown: bool,
        machines: Vec<Option<Lobby>>,
    }

    impl Net {
        fn new(builds: &[Option<u128>]) -> Net {
            let machines = builds
                .iter()
                .map(|b| {
                    b.map(|b| {
                        let mut l = Lobby::new(b);
                        l.enter();
                        l
                    })
                })
                .collect();
            Net { now: 1_000, countdown: false, machines }
        }

        fn run(&mut self, ms: u64) {
            let end = self.now + ms;
            while self.now < end {
                self.now += 50;
                for from in 0..self.machines.len() {
                    let mut out = Vec::new();
                    let Some(m) = &mut self.machines[from] else { continue };
                    m.tick(self.now, self.countdown, |to, msg| {
                        // As the loader: nothing reaches a player who did not announce themself,
                        // and the local player is not one of them.
                        if to == To::Host && from == 0 {
                            return false;
                        }
                        out.push((to, msg.encode()));
                        true
                    });
                    for (to, bytes) in out {
                        for (at, other) in self.machines.iter_mut().enumerate() {
                            if at != from
                                && (to == To::Everyone || at == 0)
                                && let Some(other) = other
                            {
                                other.heard(self.now, from as u32, Message::decode(&bytes).unwrap());
                            }
                        }
                    }
                }
            }
        }

        fn agreed(&self) -> Vec<Option<u8>> {
            self.machines.iter().map(|m| m.as_ref().and_then(Lobby::agreed)).collect()
        }
    }

    #[test]
    fn messages_survive_the_trip() {
        for m in [Message::Hello { build: 7 << 100 }, Message::Answer { build: 9, same: 0b101 }] {
            assert_eq!(Message::decode(&m.encode()), Some(m));
        }
        assert_eq!(Message::decode(&[]), None);
        assert_eq!(Message::decode(&[1, 1, 0]), None);
        let mut long = Message::Hello { build: 1 }.encode();
        long.push(0);
        assert_eq!(Message::decode(&long), None);
        long[0] = 2;
        assert_eq!(Message::decode(&long[..18]), None, "another format");
    }

    #[test]
    fn everyone_has_it() {
        let mut n = Net::new(&[Some(5), Some(5), Some(5)]);
        n.run(1_000);
        assert_eq!(n.agreed(), [Some(0b111); 3]);
    }

    #[test]
    fn one_without_it_or_with_another_build_is_left_out() {
        let mut n = Net::new(&[Some(5), None, Some(5)]);
        n.run(1_000);
        assert_eq!(n.agreed(), [Some(0b101), None, Some(0b101)]);
        let mut n = Net::new(&[Some(5), Some(6), Some(5)]);
        n.run(1_000);
        assert_eq!(n.agreed(), [Some(0b101), None, Some(0b101)]);
        // A host without it never answers; a host with another build does not count for me.
        let mut n = Net::new(&[None, Some(5), Some(5)]);
        n.run(1_000);
        assert_eq!(n.agreed(), [None; 3]);
        let mut n = Net::new(&[Some(6), Some(5), Some(5)]);
        n.run(1_000);
        assert_eq!(n.agreed(), [Some(0b001), None, None]);
    }

    #[test]
    fn players_come_and_go() {
        let mut n = Net::new(&[Some(5), Some(5), Some(5)]);
        n.run(1_000);
        n.machines[2] = None;
        n.machines[0].as_mut().unwrap().player_left(2);
        n.run(300);
        assert_eq!(n.agreed(), [Some(0b011), Some(0b011), None]);
        let mut back = Lobby::new(5);
        back.enter();
        n.machines[2] = Some(back);
        n.run(1_000);
        assert_eq!(n.agreed(), [Some(0b111); 3]);
        // One whose plugin stops talking is dropped in time.
        n.machines[1] = None;
        n.run(13_000);
        assert_eq!(n.agreed(), [Some(0b101), None, Some(0b101)]);
    }

    #[test]
    fn nothing_changes_during_the_countdown() {
        let mut n = Net::new(&[Some(5), Some(5), None]);
        n.run(1_000);
        n.countdown = true;
        let mut late = Lobby::new(5);
        late.enter();
        n.machines[2] = Some(late);
        n.run(5_000);
        assert_eq!(n.agreed(), [Some(0b011); 3], "the newcomer hears the frozen answer too");
        n.countdown = false;
        n.run(3_000);
        assert_eq!(n.agreed(), [Some(0b011); 3], "still frozen while the match loads");
        n.run(5_000);
        assert_eq!(n.agreed(), [Some(0b111); 3], "a countdown that was called off");
    }

    #[test]
    fn a_failed_send_keeps_the_old_answer() {
        let mut host = Lobby::new(5);
        host.enter();
        host.heard(0, 1, Message::Hello { build: 5 });
        host.tick(0, false, |_, _| true);
        assert_eq!(host.agreed(), Some(0b11));
        host.heard(100, 2, Message::Hello { build: 5 });
        host.tick(100, false, |_, _| false);
        assert_eq!(host.agreed(), Some(0b11));
        host.tick(400, false, |_, _| true);
        assert_eq!(host.agreed(), Some(0b111));
    }

    #[test]
    fn the_answer_outlives_the_lobby_until_the_next_one() {
        let mut l = Lobby::new(5);
        l.enter();
        l.heard(0, 0, Message::Answer { build: 5, same: 0b11 });
        l.heard(0, 1, Message::Answer { build: 5, same: 0b1 }); // not the host
        l.leave();
        l.heard(0, 0, Message::Answer { build: 5, same: 0 });
        assert_eq!(l.agreed(), Some(0b11));
        l.enter();
        assert_eq!(l.agreed(), None);
    }

    #[test]
    fn builds_have_their_own_fingerprint() {
        assert_eq!(fingerprint(b""), 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d);
        assert_ne!(fingerprint(b"a"), fingerprint(b"b"));
    }
}
