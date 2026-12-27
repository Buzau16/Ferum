use crate::CliApp::{App, ApplicationArgument, ValueType};

pub struct ArgumentBuilder{
    Argument: ApplicationArgument
}


impl ArgumentBuilder{
    pub fn Create() -> Self{
        return Self{
            Argument: ApplicationArgument{
                FlagShort: None,
                FlagLong: None,
                Input: None,
                Required: false,
                Description: None,
                ValueT: None
            }
        }
    }

    pub fn Short(mut self, flag: char) -> Self{
        self.Argument.FlagShort = Some(flag);
        return self
    }

    pub fn Long(mut self, flag: impl Into<String>) -> Self{
        self.Argument.FlagLong = Some(flag.into());
        return self
    }

    pub fn Input(mut self, input: impl Into<String>) -> Self{
        self.Argument.Input = Some(input.into());
        return self
    }

    pub fn Desc(mut self, desc: impl Into<String>) -> Self{
        self.Argument.Description = Some(desc.into());
        return self
    }

    pub fn Req(mut self, required: bool) -> Self{
        self.Argument.Required = required;
        return self
    }

    pub fn ValueType(mut self, value_type: ValueType) -> Self{
        self.Argument.ValueT = Some(value_type);
        return self
    }

    pub fn Build(self) -> ApplicationArgument{
        return self.Argument;
    }

}