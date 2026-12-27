use crate::CliApp::{ApplicationArgument, ApplicationConfig, Version};
pub struct App{
    Config: ApplicationConfig,
    Arguments: Vec<ApplicationArgument>
}


impl App{
    pub fn Create(config: ApplicationConfig, arguments: Vec<ApplicationArgument>) -> Self{
        return Self{
            Config: config,
            Arguments: arguments
        }
    }

    //Getters
    pub fn GetVersion(self) -> Version{
        return self.Config.Version.unwrap();
    }
}