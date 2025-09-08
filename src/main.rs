use std::fs::File;

use clap::{Args as ClapArgs, Parser};
use sampler_rs::device_settings::*;
use sampler_rs::{connect, run, FakeClock, RealClock};

/// Parser for the CLI app
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// The url of the device
    #[arg(short, long)]
    url: String,

    // Path to output file to save results to
    #[arg(short, long)]
    path: String,

    /// Number of times to sample from the device
    #[arg(short, long, default_value_t = 3600)]
    count: usize,

    /// Device type
    #[arg(short, long, default_value_t = DeviceType::Default)]
    pub device: DeviceType,

    /// Device commands for custom device
    #[command(flatten)]
    custom: InnerArgs,

    /// Use a fake clock to simulate sleeps between samples
    /// for use in testing.
    #[arg(long, hide = true, default_value_t = false)]
    fast_forward: bool,
}

/// Inner arguments defining commands for a custom device
#[derive(ClapArgs, Debug)]
pub struct InnerArgs {
    /// Identity command for custom device
    #[arg(long)]
    identity_command: Option<String>,

    /// Read command for custom device
    #[arg(long)]
    read_command: Option<String>,
}

// Run the cli
fn main() {
    let args = Args::parse();
    let mut device = args.device;

    // set custom read and identity commands if device type is custom
    if let DeviceType::Custom(_) = device {
        if let (Some(idn), Some(read)) = (&args.custom.identity_command, &args.custom.read_command)
        {
            let cmds = DynamicDeviceCommands::new(idn.clone(), read.clone());
            device.set_custom_cmds(cmds);
        } else {
            eprintln!("Custom device requires --identity-command and --read-command");
            std::process::exit(1);
        }
    };

    let (socket, _name) = connect(&args.url, &device.commands().idn_as_bytes());

    let mut file = File::create(args.path).expect("failed to open output file");

    // Fast forward using fake clock in testing
    if args.fast_forward {
        println!("fast");
        let mut clock = FakeClock::new(chrono::Utc::now());
        run(
            &mut file,
            &socket,
            args.count,
            &device.commands().read_as_bytes(),
            &mut clock,
        );
    } else {
        let mut clock = RealClock;
        run(
            &mut file,
            &socket,
            args.count,
            &device.commands().read_as_bytes(),
            &mut clock,
        );
    }
}
