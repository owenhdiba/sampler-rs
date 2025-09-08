use std::io;
use std::io::Write;
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use socket2::{Domain, Socket, Type};

pub mod device_settings;
pub mod test_utils;

/// Trait to measure current time and sleep
pub trait Clock {
    fn now(&self) -> Instant; // monotonic time
    fn sleep(&mut self, d: Duration); // block/advance time
    fn wall_time(&self) -> DateTime<Utc>; // human-readable wall clock
}

/// Measures time and sleeps between samples
pub struct RealClock;

impl Clock for RealClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
    fn sleep(&mut self, d: Duration) {
        std::thread::sleep(d)
    }
    fn wall_time(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

/// Used to mimic sleeps in tests
pub struct FakeClock {
    base_instant: Instant,
    elapsed: Duration,
    base: DateTime<Utc>,
}

impl FakeClock {
    pub fn new(start: DateTime<Utc>) -> Self {
        Self {
            base_instant: Instant::now(),
            elapsed: Duration::ZERO,
            base: start,
        }
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Instant {
        self.base_instant + self.elapsed
    }
    /// Instead of sleeping, fast forward by advancing the clock time
    ///  by sleep duration
    fn sleep(&mut self, d: Duration) {
        self.elapsed += d;
    }
    /// Wall time since creation
    fn wall_time(&self) -> DateTime<Utc> {
        self.base + chrono::Duration::from_std(self.elapsed).unwrap()
    }
}

/// Trait for socket or something that mimics a socket in testing
pub trait SocketLike {
    ///Send a message to the socket
    fn send(&self, buf: &[u8]) -> io::Result<usize>;
    /// Recieve a message from the socket
    fn recv_text(&self) -> std::io::Result<String>;
}
impl SocketLike for socket2::Socket {
    fn send(&self, buf: &[u8]) -> std::io::Result<usize> {
        self.send(buf)
    }
    fn recv_text(&self) -> io::Result<String> {
        let mut buf = Vec::<u8>::with_capacity(1024);
        let mut acc = Vec::new();

        // loop until we hit a new line character
        loop {
            let n = self
                .recv(buf.spare_capacity_mut())
                .expect("failed to receive response");
            if n == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "connection closed",
                ));
            }
            unsafe {
                buf.set_len(n);
            }
            acc.extend_from_slice(&buf);
            buf.clear();

            if let Some(pos) = acc.iter().position(|&b| b == b'\n') {
                let line = acc.drain(..=pos).collect::<Vec<u8>>();
                return Ok(String::from_utf8(line)
                    .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "utf8 decode failed"))?
                    .trim()
                    .to_string());
            }
        }
    }
}

/// Connect to a device over a socket at adresss `url` on port 5025
pub fn connect(url: &str, idn_command: &[u8]) -> (socket2::Socket, String) {
    connect_on(url, 5025, idn_command)
}

pub(crate) fn connect_on(host: &str, port: u16, idn_command: &[u8]) -> (socket2::Socket, String) {
    const TIMEOUT: Duration = Duration::from_secs(5);
    let address = format!("{host}:{port}")
        .to_socket_addrs()
        .unwrap()
        .next()
        .unwrap();
    let domain = match address {
        SocketAddr::V4(_) => Domain::IPV4,
        SocketAddr::V6(_) => Domain::IPV6,
    };
    let socket = Socket::new(domain, Type::STREAM, None).unwrap();
    socket.set_read_timeout(Some(TIMEOUT)).unwrap();
    socket.set_write_timeout(Some(TIMEOUT)).unwrap();
    socket.connect_timeout(&address.into(), TIMEOUT).unwrap();
    socket.send(idn_command).unwrap();
    let name = &socket.recv_text().unwrap();
    (socket, name.to_string())
}

/// Poll the device over the socket a set number of times
/// at a set sample rate.
pub fn poll<'a, S: SocketLike, C: Clock + ?Sized>(
    read_command: &'a [u8],
    socket: &'a S,
    count: usize,
    clock: &'a mut C,
) -> impl Iterator<Item = (String, f32)> + 'a {
    const SAMPLE_RATE: f32 = 1.0; // seconds
    let start = clock.now();
    (0..count).map(move |i| {
        socket
            .send(read_command)
            .expect("failed to send read command");

        // aim to sample every `SAMPLE_RATE` seconds
        let target = start + Duration::from_secs_f32(((i + 1) as f32) * SAMPLE_RATE);
        let now = clock.now();
        if target > now {
            clock.sleep(target - now);
        }
        let wall = clock.wall_time().format("%Y-%m-%d %H:%M:%S").to_string();
        let raw_sample = socket.recv_text().unwrap();
        let sample = raw_sample
            .parse::<f32>()
            .expect("failed to parse poll result into float");
        (wall, sample)
    })
}

/// Poll the connected device and write the output to a file.
pub fn run<W: Write, S: SocketLike, C: Clock + ?Sized>(
    file: &mut W,
    socket: &S,
    sample_count: usize,
    send_command: &[u8],
    clock: &mut C,
) {
    file.write_all(b"time, sample\n")
        .expect("failed to write output header");
    for (time, sample) in poll(send_command, socket, sample_count, clock) {
        file.write_all(format!("{time}, {sample}\n").as_bytes())
            .expect("failed to write sample");
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;

    use super::*;

    struct MockFile {
        pub data: Vec<u8>,
    }
    impl MockFile {
        fn new() -> Self {
            Self { data: Vec::new() }
        }
    }

    impl Write for MockFile {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.data.extend_from_slice(buf);
            Ok(buf.len()) // Return how many bytes we "wrote"
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(()) // Nothing to flush for in-memory
        }

        // write_all is automatically provided by the trait!
    }

    struct FakeSocket {
        responses: RefCell<VecDeque<String>>,
        sent: RefCell<Vec<Vec<u8>>>,
    }

    impl FakeSocket {
        fn new(responses: Vec<String>) -> Self {
            FakeSocket {
                responses: RefCell::new(VecDeque::from(responses)),
                sent: RefCell::new(Vec::new()),
            }
        }
    }

    impl SocketLike for FakeSocket {
        fn send(&self, buf: &[u8]) -> std::io::Result<usize> {
            self.sent.borrow_mut().push(buf.to_vec());
            Ok(buf.len())
        }
        fn recv_text(&self) -> std::io::Result<String> {
            self.responses
                .borrow_mut()
                .pop_front()
                .map(|s| s.trim().to_string())
                .ok_or_else(|| {
                    std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "no more responses")
                })
        }
    }

    #[test]
    fn test_poll() {
        let responses = vec!["0.1".to_string(), "0.2".to_string(), "0.3".to_string()];
        let expected: Vec<f32> = responses
            .iter()
            .map(|s| s.parse::<f32>().unwrap())
            .collect();
        let fake_socket = FakeSocket::new(responses);
        let mut clock = FakeClock::new(Utc::now());
        let output: Vec<f32> = poll(b"fake_string", &fake_socket, 3, &mut clock)
            .map(|(_, b)| b)
            .collect();

        assert_eq!(output, expected);
    }
    #[test]
    fn test_run() {
        let mut file = MockFile::new();
        let mut clock = FakeClock::new(chrono::Utc::now());
        let responses = vec!["0.1".to_string(), "0.2".to_string(), "0.3".to_string()];
        let fake_socket = FakeSocket::new(responses);
        run(&mut file, &fake_socket, 3, b"hello", &mut clock);
        let output = String::from_utf8(file.data).unwrap();
        test_utils::validate_output(&output);
    }
}
