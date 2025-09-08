use std::fmt;
use std::str::FromStr;

fn with_newline(cmd: &str) -> Vec<u8> {
    let mut v = cmd.as_bytes().to_vec();
    if !v.ends_with(b"\n") {
        v.push(b'\n');
    }
    v
}
/// A trait for accessing device commands.
///
/// This trait provides methods to retrieve common read and identification commands
/// as both string slices and byte vectors.
pub trait DeviceCommands {
    /// Gets the command for reading data from the device.
    fn read(&self) -> &str;
    /// Gets the command for retrieving the device's identity.
    fn idn(&self) -> &str;
    /// Gets the read command as a byte vector, with a trailing newline character.
    fn read_as_bytes(&self) -> Vec<u8> {
        with_newline(self.read())
    }
    /// Gets the identity command as a byte vector, with a trailing newline character.
    fn idn_as_bytes(&self) -> Vec<u8> {
        with_newline(self.idn())
    }
}

/// Static device commands for presets
#[derive(Debug, Clone)]
pub struct StaticDeviceCommands {
    pub read: &'static str,
    pub idn: &'static str,
}

impl StaticDeviceCommands {
    pub const fn new(read: &'static str, idn: &'static str) -> Self {
        Self { read, idn }
    }
}
impl DeviceCommands for StaticDeviceCommands {
    fn read(&self) -> &str {
        self.read
    }
    fn idn(&self) -> &str {
        self.idn
    }
}

/// Dynamic device commands for custom device types
#[derive(Debug, Clone)]
pub struct DynamicDeviceCommands {
    pub read: String,
    pub idn: String,
}

impl DynamicDeviceCommands {
    pub const fn new(read: String, idn: String) -> Self {
        Self { read, idn }
    }
}
impl DeviceCommands for DynamicDeviceCommands {
    fn read(&self) -> &str {
        &self.read
    }
    fn idn(&self) -> &str {
        &self.idn
    }
}

#[derive(Debug, Clone, Default)]
pub enum DeviceType {
    #[default]
    Default,
    Oscilloscope,
    SpectrumAnalyzer,
    Custom(Option<DynamicDeviceCommands>),
}

impl FromStr for DeviceType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "default" => Ok(DeviceType::Default),
            "oscilloscope" => Ok(DeviceType::Oscilloscope),
            "spectrum-analyzer" => Ok(DeviceType::SpectrumAnalyzer),
            "custom" => Ok(DeviceType::Custom(None)),
            _ => Err(format!("Invalid instrument: {s}")),
        }
    }
}

impl DeviceType {
    pub fn commands(&self) -> &dyn DeviceCommands {
        match self {
            Self::Default => &DEFAULT_CMDS,
            Self::Oscilloscope => &OSCILLOSCOPE_CMDS,
            Self::SpectrumAnalyzer => &SPECTRUM_CMDS,
            Self::Custom(Some(cmds)) => cmds,
            Self::Custom(None) => panic!("Custom commands not set yet"),
        }
    }
    pub fn set_custom_cmds(&mut self, cmds: DynamicDeviceCommands) {
        if let DeviceType::Custom(slot) = self {
            *slot = Some(cmds);
        } else {
            panic!("set_commands only valid on Custom variant");
        }
    }
}
impl fmt::Display for DeviceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceType::Default => write!(f, "default"),
            DeviceType::Oscilloscope => write!(f, "oscilloscope"),
            DeviceType::SpectrumAnalyzer => write!(f, "spectrum anlayzer"),
            DeviceType::Custom(_) => write!(f, "custom"),
        }
    }
}

pub const OSCILLOSCOPE_CMDS: StaticDeviceCommands =
    StaticDeviceCommands::new(":WAV:DATA?", "*IDN?");
pub const SPECTRUM_CMDS: StaticDeviceCommands =
    StaticDeviceCommands::new(":MEAS:POW:CHPO?", "*IDENTITY?");
pub const DEFAULT_CMDS: StaticDeviceCommands = StaticDeviceCommands::new(":CALC:MARK1:Y?", "*IDN?");

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_idn_as_bytes() {
        assert_eq!(DEFAULT_CMDS.idn_as_bytes(), b"*IDN?\n")
    }
}
