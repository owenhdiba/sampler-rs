use std::f64::consts::PI;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

struct Count {
    current: i64,
}

impl Default for Count {
    fn default() -> Self {
        Self {
            current: (PI * 10.0 / 2.0) as i64,
        }
    }
}

impl Iterator for Count {
    type Item = f64;

    fn next(&mut self) -> Option<Self::Item> {
        self.current += 1;
        Some(self.current as f64)
    }
}

/// Mock device that sends samples of a cosine function over a socket.
#[derive(Default)]
struct MockDevice {
    count: Count,
}

impl MockDevice {
    /// Handle a connection from a client
    ///
    /// Receives commands from the client and sends responses.
    fn handle(&mut self, mut stream: TcpStream) {
        let client_address = stream
            .peer_addr()
            .expect("failed to extract client address");
        println!("connection to {client_address} established.");

        let reader = BufReader::new(stream.try_clone().expect("failed to create stream handle"));
        'lines: for cmd in reader.lines().map_while(Result::ok) {
            match cmd.as_str() {
                "*IDN?" => writeln!(stream, "Test device: v1.0").expect("failed to send response"),
                ":CALC:MARK1:Y?" => {
                    let sample = f64::cos(PI * self.count.next().unwrap() / 10.0).powi(2);
                    println!("  sending {sample:.5}");
                    writeln!(stream, "{sample:.5}").expect("failed to send response");
                }
                _ if cmd.ends_with('?') => {
                    // requester expects some sort of response
                    writeln!(stream, "unknown").expect("failed to send response");
                }
                _ => {
                    println!("unknown command: {cmd}");
                    break 'lines;
                }
            };
        }
        println!("  socket closed: exiting loop.");
    }
}

fn main() -> std::io::Result<()> {
    const LISTEN: &str = "localhost:5025";
    let mut mock_device = MockDevice::default();
    let listener = TcpListener::bind(LISTEN)?;

    // Check what we actually bound to
    match listener.local_addr()? {
        std::net::SocketAddr::V4(addr) => {
            println!("Listening on IPv4 tcp {}...", addr);
            //let _ = stdout().flush();
        }
        std::net::SocketAddr::V6(addr) => {
            println!("Listening on IPv6 tcp {}...", addr);
            //let _ = stdout().flush();
        }
    }

    // accept connections and process them serially
    for stream in listener.incoming() {
        mock_device.handle(stream?);
    }
    Ok(())
}
