#![allow(dead_code)]
use colors_rs::{self, Color};
use std::env::args;

pub mod path;

#[derive(Debug, Clone)]
pub struct Flag {
    pub name: String,
    pub value: usize,
    pub bio: String,
    pub alias: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Flags {
    pub flags: Vec<Flag>,
    pub args: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum ErrorsTypes {
    Null,
    Few,
    None,
}

pub enum Colors {
    Blue,
    Red,
    Meta,
    Green,
    Yellow,
    None,
}

pub enum Alias<'flag> {
    All,
    Current(&'flag str),
}

#[derive(Debug, Clone)]
pub struct Errors {
    pub types: ErrorsTypes,
    pub value: String,
}

pub fn new() -> Flags {
    let flag = Flags {
        flags: Vec::new(),
        args: args().collect(),
    };

    flag
}

pub trait Core {
    fn add(&mut self, fl: &str);
    fn get(&mut self, fl: &str) -> Option<&mut Flag>;
    fn get_name(&self, fl: &str) -> Option<&String>;
    fn get_status(&self, fl: &str) -> bool;
    fn get_pos(&self, fl: &str) -> usize;
    fn get_bio(&self, fl: &str) -> Option<&String>;
    fn parse(&self, fl: &str) -> Result<Vec<String>, Errors>;
    fn gen_help(&mut self, color: Colors);
    fn search_subarg(&self, fl: &str) -> Vec<String>;
    fn alias<'flag>(&self, flag: Alias<'flag>) -> Vec<String>;
}

pub trait Value {
    fn set_value(&mut self, val: usize) -> Option<&mut Flag>;
    fn clear(&mut self) -> Option<&mut Flag>;
    fn add_alias(&mut self, val: &str) -> Option<&mut Flag>;
    fn rem_alias(&mut self, val: &str) -> Option<&mut Flag>;
    fn set_bio(&mut self, val: &str) -> Option<&mut Flag>;
}

impl Core for Flags {
    fn add(&mut self, fl: &str) {
        let mut status = true;

        for i in &self.flags {
            if i.name == fl {
                status = false;
            }
        }

        match status {
            x if x => {
                let flag = Flag {
                    name: fl.to_string(),
                    value: 0,
                    bio: String::new(),
                    alias: Vec::new(),
                };
                self.flags.push(flag);
            }
            _ => {}
        }
    }
    fn get(&mut self, fl: &str) -> Option<&mut Flag> {
        for i in &mut self.flags {
            if i.name == fl {
                return Some(i);
            }
        }
        None
    }
    fn get_name(&self, fl: &str) -> Option<&String> {
        for i in &self.flags {
            if i.name == fl {
                return Some(&i.name);
            }
        }

        None
    }
    fn get_status(&self, fl: &str) -> bool {
        let mut status = false;

        for v in &self.flags {
            if v.name == fl || v.alias.contains(&fl.to_string()) {
                for i in &self.args {
                    if *i == v.name || v.alias.contains(i) {
                        status = true
                    }
                }
            }
        }

        status
    }
    fn parse(&self, fl: &str) -> Result<Vec<String>, Errors> {
        if self.args.contains(&fl.to_string()) {
            let mut pos: usize = 0;
            let mut val: usize = 0;
            let flags: Vec<String> = self.alias(Alias::All);

            let mut flag_name = "";
            let mut flag_val: usize = 0;

            for i in &self.flags {
                if i.name == fl || i.alias.contains(&fl.to_string()) {
                    flag_name = &i.name;
                    flag_val = i.value.clone();

                    for v in 0..self.args.len() {
                        if self.args[v] == i.name || i.alias.contains(&self.args[v].to_string()) {
                            pos = v;
                            val = i.value;
                        }
                    }

                    if i.value == 0 {
                        return Err(Errors {
                            types: ErrorsTypes::Null,
                            value: format!("Flag '{}' has a null value", flag_name).to_string(),
                        });
                    }

                    if pos + i.value >= self.args.len() {
                        return Err(Errors {
                            types: ErrorsTypes::Few,
                            value: format!("Too few args: expected {}", flag_val).to_string(),
                        });
                    }
                }
            }

            match pos {
                0 => {
                    return Err(Errors {
                        types: ErrorsTypes::None,
                        value: format!("Flag '{}' not in args", flag_name).to_string(),
                    })
                }
                _ => {
                    let mut res: Vec<String> = Vec::new();
                    for v in 1..=val {
                        let f = &self.args[pos + v];
                        if flags.contains(f) == true {
                            return Err(Errors {
                                types: ErrorsTypes::Few,
                                value: format!("Too few args: expected {}", flag_val).to_string(),
                            });
                        } else {
                            res.push(f.clone());
                        }
                    }
                    Ok(res)
                }
            }
        } else {
            Err(Errors {
                types: ErrorsTypes::None,
                value: "Flag not in args".to_string(),
            })
        }
    }
    fn get_pos(&self, fl: &str) -> usize {
        for i in 0..self.args.len() {
            if &self.args[i] == fl {
                return i;
            }
        }

        return 0;
    }
    fn get_bio(&self, fl: &str) -> Option<&String> {
        for i in &self.flags {
            if i.name == fl {
                return Some(&i.bio);
            }
        }
        return None;
    }
    fn gen_help(&mut self, color: Colors) {
        self.add("--help");
        self.get("--help").set_bio("Open help menu");
        if self.get_status("--help") {
            println!("Help:\n");
            for i in &self.flags {
                if i.name != "--help" {
                    let it = i.name.as_str();
                    println!(
                        "{} — {}",
                        match color {
                            Colors::Blue => it.blue(),
                            Colors::Red => it.red(),
                            Colors::Meta => it.purple(),
                            Colors::Green => it.green(),
                            Colors::Yellow => it.yellow(),
                            Colors::None => it.white(),
                        },
                        i.bio
                    )
                }
            }
            println!(
                "\nType {} to open this menu",
                match color {
                    Colors::Blue => "--help".blue(),
                    Colors::Red => "--help".red(),
                    Colors::Meta => "--help".purple(),
                    Colors::Green => "--help".green(),
                    Colors::Yellow => "--help".yellow(),
                    Colors::None => "--help".white(),
                }
            )
        }
    }
    fn alias<'flag>(&self, flag: Alias<'flag>) -> Vec<String> {
        let mut flags: Vec<String> = Vec::new();
        for i in &self.flags {
            if let Alias::Current(flag) = flag {
                if i.name == flag {
                    flags.push(i.name.clone());
                    for v in &i.alias {
                        flags.push(v.clone());
                    }
                }
            } else {
                flags.push(i.name.clone());
                for v in &i.alias {
                    flags.push(v.clone());
                }
            }
        }
        flags
    }
    fn search_subarg(&self, fl: &str) -> Vec<String> {
        let mut pos: usize = 0;
        let mut path: Vec<String> = Vec::new();

        let flags = self.alias(Alias::All);

        for f in 0..self.args.len() {
            if self.args[f] == fl {
                pos = f;
            }
        }

        for f in &self.flags {
            if fl == f.name {
                pos += f.value;
            }
        }

        if pos != 0 {
            for i in pos + 1..self.args.len() {
                if flags.contains(&self.args[i]) == false {
                    path.push(self.args[i].to_string());
                } else {
                    break;
                }
            }
        }

        path
    }
}

impl Value for Option<&mut Flag> {
    fn set_value(&mut self, val: usize) -> Option<&mut Flag> {
        match self {
            Some(v) => {
                v.value = val;
                Some(v)
            }
            None => None,
        }
    }
    fn clear(&mut self) -> Option<&mut Flag> {
        match self {
            Some(v) => {
                v.value = 0;
                for _ in 0..v.alias.len() {
                    v.alias.remove(0);
                }
                Some(v)
            }
            None => None,
        }
    }
    fn add_alias(&mut self, val: &str) -> Option<&mut Flag> {
        match self {
            Some(v) => {
                v.alias.push(val.to_string());
                Some(v)
            }
            None => None,
        }
    } //TODO: сделать проверку
    fn rem_alias(&mut self, val: &str) -> Option<&mut Flag> {
        match self {
            Some(v) => {
                for i in 0..v.alias.len() {
                    if v.alias[i] == val {
                        v.alias.remove(i);
                    }
                }
                Some(v)
            }
            None => None,
        }
    }
    fn set_bio(&mut self, val: &str) -> Option<&mut Flag> {
        match self {
            Some(v) => {
                v.bio = val.to_string();
                Some(v)
            }
            None => None,
        }
    }
}
