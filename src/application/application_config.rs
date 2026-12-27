use std::fmt;
use std::fmt::Formatter;

pub struct ApplicationConfig {
    pub(crate) Name: String,
    pub(crate) Version: Option<Version>,
    pub(crate) Description: Option<String>,
}

pub struct Version{
    Major: u8,
    Minor: u8,
    Patch: u8,
}

impl From<(u8, u8, u8)> for Version{
    fn from(version: (u8, u8, u8)) -> Self{
        return Self{
            Major: version.0,
            Minor: version.1,
            Patch: version.2
        }
    }
}

impl fmt::Display for Version{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.Major, self.Minor, self.Patch)
    }
}