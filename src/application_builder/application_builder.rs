use crate::CliApp::{App, ApplicationArgument, ApplicationConfig, Version};

pub struct AppBuilder{
    Config: ApplicationConfig,
    Arguments: Vec<ApplicationArgument>
}

impl AppBuilder{
    pub fn Create(name: impl Into<String>) -> Self{
        return Self{
            Config: ApplicationConfig {
                Name: name.into(),
                Version: None,
                Description: None
            },
            Arguments: Vec::new()
        }
    }

    pub fn Version(mut self, version: impl Into<Version>) -> Self{
        self.Config.Version = Some(version.into());
        return self
    }

    pub fn Description(mut self, description: impl Into<String>) -> Self{
        self.Config.Description = Some(description.into());
        return self
    }

    pub fn Argument(mut self, argument: ApplicationArgument) -> Self{
        self.Arguments.push(argument);
        return self
    }

    pub fn Build(self) -> App{
        return App::Create(self.Config, self.Arguments)
    }
}