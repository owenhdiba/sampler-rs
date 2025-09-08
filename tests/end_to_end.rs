use std::fs;
use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use sampler_rs::test_utils;

// Important to use localhost rather than 127.0.0.1
// because IP version may mismatch between client and server
const TEST_ADDRESS: &str = "localhost:5025";

// Simple function to test if server is listening
fn is_server_ready(address: &str) -> bool {
    TcpStream::connect(address).is_ok()
}

// Wait for the server to be ready with a timeout
fn wait_for_server_ready(address: &str) {
    let max_attempts = 100; // 5 seconds total
    for i in 0..max_attempts {
        if is_server_ready(address) {
            println!("Server is ready after {} attempts", i + 1);
            return;
        }
        if i % 10 == 0 {
            println!("Waiting for server... attempt {}", i + 1);
        }
        sleep(Duration::from_millis(50));
    }
    panic!("Server failed to start within 5 seconds");
}

fn is_address_in_use() -> bool {
    // Try to bind a TcpListener to the given address
    match TcpListener::bind(TEST_ADDRESS) {
        // If the bind is successful, the address is not in use.
        // We can immediately drop the listener to free the address.
        Ok(_listener) => {
            println!("Address {} is available.", TEST_ADDRESS);
            false
        }
        // If the bind fails, check the kind of error
        Err(e) => {
            if e.kind() == ErrorKind::AddrInUse {
                println!("Address {} is already in use.", TEST_ADDRESS);
                true
            } else {
                // Handle other potential errors (e.g., permission denied)
                eprintln!("Error binding to address {}: {}", TEST_ADDRESS, e);
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_end_to_end() {
        if is_address_in_use() {
            panic!("Port 5025 is already in use")
        }
        #[allow(clippy::zombie_processes)]
        let mut server = Command::new("./target/debug/mock-device")
            .current_dir(".")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("failed to spawn process");

        wait_for_server_ready(TEST_ADDRESS);

        let path = tempfile::NamedTempFile::new()
            .expect("failed to create temp file")
            .into_temp_path(); // file will live until `path` is dropped

        let child = Command::new("target/debug/sampler-rs")
            .args([
                "--url",
                "localhost",
                "--path",
                path.to_str().unwrap(),
                "--count",
                "10",
                "--fast-forward",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .expect("failed to spawn process");

        let output = child.wait_with_output().expect("failed to wait on sampler");

        assert!(output.status.success());
        let content = fs::read_to_string(&path).expect("failed to read temp file");
        test_utils::validate_output(&content);

        // cleanup: kill server if still running
        let _ = server.kill();
    }
}
