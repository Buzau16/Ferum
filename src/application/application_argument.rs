pub enum ValueType{
    INT,
    PATH,
    BOOL,
    SWITCH,
    STRING,
}

pub enum ArgumentValue{
    INT(i64),
    PATH(std::path::PathBuf),
    BOOL(bool),
    STRING(String),
}

pub struct ApplicationArgument {
    pub(crate) FlagShort: Option<char>,
    pub(crate) FlagLong: Option<String>,
    pub(crate) Input: Option<String>,
    pub(crate) Description: Option<String>,
    pub(crate) Required: bool,
    pub(crate) ValueT: Option<ValueType>,
}