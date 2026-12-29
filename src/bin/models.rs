use std::collections::HashMap;


pub struct User {
    api_key: String, //I need to learn lifetimes
    // counsel_configs: Vec<CounselConfig>,
}

pub struct Counsel { 
    counsel_members :Vec<Member>,
}

impl Counsel {
    fn build_counsel() {
        todo!()
    }

    fn ask_members(&self) -> String {todo!()}
    //send prompt to CounselMembers listen for response

    fn save_counsel_config(&self, /*CounselConfig*/) -> Result<(), std::io::Error>{
        //write config to a file or DB //potential inversion opporunity

        todo!()
    }
}

pub struct CounselMember {
    prompt: String,
    token_count: u32,
    chat_output: String, //is this a string or list? I have to figure out if memory is important
    model: String

}

impl CounselMember {

    pub fn new(model:&str, api_key: &str) -> Self { //I wonder if this works bettter as an enum
        Self {
            prompt: todo!(),
            token_count: 0,
            chat_output: String::from(""),
            model: model.to_string(),

        }
    }


    //optional method to override default prompt
    pub fn user_prompt(&mut self, user_input: &str) {
        self.prompt = user_input.to_string()
    }

}
pub struct Provider;

fn main() {

}