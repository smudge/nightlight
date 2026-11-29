use std::fmt;

/// Whether night light is on or off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Night light is on.
    On,
    /// Night light is off.
    Off,
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Status::On => write!(f, "on"),
            Status::Off => write!(f, "off"),
        }
    }
}

impl Status {
    pub(crate) fn from_bool(on: bool) -> Status {
        match on {
            true => Status::On,
            false => Status::Off,
        }
    }

    /// `true` if night light is on.
    pub fn as_bool(&self) -> bool {
        match self {
            Status::On => true,
            Status::Off => false,
        }
    }

    /// Whether night light is on.
    pub fn is_on(&self) -> bool {
        self.as_bool()
    }

    /// Whether night light is off.
    pub fn is_off(&self) -> bool {
        !self.as_bool()
    }
}
