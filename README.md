# Sampler-rs-rs

A Rust CLI tool for sampling data from scientific devices over TCP connections. I built this project to teach myself about using sockets and end-to-end tests in Rust, and using trait-based design patterns to allow for mocking in tests.

## Features

- Connects to devices over TCP (default port 5025)
- Sends SCPI-like commands for device identification and data reading
- Supports multiple preset device types (oscilloscope, spectrum analyzer) although the SCPI are sort of made up
- Custom device type allows SCPI commmands to be set through the CLI
- Includes 'mock device' binary for simulation of interaction with a device
- Saves data to CSV with timestamps

## Usage

### Basic Usage
Connect to an device at `device-ip:5025`, sample `count` times at a sampling rate of 1 sample a second, and write the results to `output-path`.
```bash
cargo run --bin sampler-rs --url <device-ip> --path <output-path> --count <count>
```

To get information on running the CLI:
```bash
cargo run --bin sampler-rs -- --help
```
### Device Types
A few different device types with preset commands are available:
```bash
# Default device
cargo run --bin sampler-rs -- --url 127.0.0.1 --path data.csv --device default

# Oscilloscope
cargo run --bin sampler-rs -- --url 127.0.0.1 --path data.csv --device oscilloscope

# Custom device
cargo run --bin sampler-rs -- --url 127.0.0.1 --path data.csv \
  --device custom \
  --identity-command "*IDN?" \
  --read-command "READ?"
```

### Testing with Mock Device 
This end-to-end test is automated in the test suite but can be run manually:
```bash
# Terminal 1: Start mock device
cargo run --bin mock-device

# Terminal 2: Run sampler-rs
cargo run --bin sampler-rs -- --url 127.0.0.1 --path test.csv --count 10
```

### Running Tests


### Running Unit Tests
```bash
# all tests
cargo test
# just end-to-end
cargo test --test end_to_end
```
### Pre-commit Hook
This repository includes a pre-commit hook that runs `cargo fmt` (to format the
code according to Rust’s style guidelines), `cargo clippy` (to warn of going
against best practices)  and `cargo test`
(to ensure all tests pass) before allowing a commit.

Make sure you have [pre-commit](https://pre-commit.com) installed and the hooks set up by running:
```
pre-commit install
```
This helps keep the codebase consistent and prevents commits that would break tests.

### Unstable Formatting Features
I played around with the newer merging and grouping imports features available in the nightly version of `rustfmt`. To run these unstable features:
```bash
./fmt-nighlty.sh
```
If you do not have the latest (or any) nightly version installed, running this file will trigger an update.