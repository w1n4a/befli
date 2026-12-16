use colors_rs::{self, Color};
use std::collections::HashMap;
use std::env::args;

mod help_tools;
pub mod path;

use help_tools::VecTools;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlagKey {
    id: String,
}

#[derive(Debug, Clone)]
pub struct Flag {
    pub name: String,
    pub value: usize,
    pub bio: String,
    pub alias: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Flags {
    pub flags: HashMap<String, Flag>,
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
    Current(&'flag FlagKey),
}

#[derive(Debug, Clone)]
pub struct Errors {
    pub types: ErrorsTypes,
    pub value: String,
}

pub fn new() -> Flags {
    let flag = Flags {
        flags: HashMap::new(),
        args: args().collect(),
    };

    flag
}

pub trait Core {
    fn add(&mut self, fl: &str) -> &mut Flag;
    fn get(&mut self, fl: &FlagKey) -> Option<&mut Flag>;
    fn get_name(&self, fl: &FlagKey) -> Option<&String>;
    fn get_status(&self, fl: &FlagKey) -> bool;
    fn get_pos(&self, fl: &FlagKey) -> Option<usize>;
    fn get_bio(&self, fl: &FlagKey) -> Option<&String>;
    fn parse(&self, fl: &FlagKey) -> Result<Vec<String>, Errors>;
    fn gen_help(&mut self, color: Colors);
    fn search_subarg(&self, fl: &FlagKey) -> Vec<String>;
    fn alias<'flag>(&self, flag: Alias<'flag>) -> Vec<String>;
}

pub trait Value {
    fn set_value(&mut self, val: usize) -> &mut Flag;
    fn add_alias(&mut self, val: &str) -> &mut Flag;
    fn set_bio(&mut self, val: &str) -> &mut Flag;
    fn key(&self) -> FlagKey;
}

impl Core for Flags {
    fn add(&mut self, fl: &str) -> &mut Flag {
        let mut status = true;

        if self.alias(Alias::All).contains(&fl.to_string()) {
            status = false;
        }

        match status {
            x if x => {
                let flag = Flag {
                    name: fl.to_string(),
                    value: 0,
                    bio: String::new(),
                    alias: Vec::new(),
                };
                self.flags.insert(fl.to_string(), flag);
                self.flags.get_mut(&fl.to_string()).unwrap()
            }
            _ => panic!("Befli: this flag is exists"),
        }
    }
    fn get(&mut self, fl: &FlagKey) -> Option<&mut Flag> {
        self.flags.get_mut(&fl.id)
    }
    fn get_name(&self, fl: &FlagKey) -> Option<&String> {
        if let Some(i) = self.flags.get(&fl.id) {
            Some(&i.name)
        } else {
            None
        }
    }
    fn get_status(&self, fl: &FlagKey) -> bool {
        let mut status = false;
        let Some(v) = self.flags.get(&fl.id) else {
            return false;
        };

        for i in &self.args {
            if *i == v.name || v.alias.contains(i) {
                status = true
            }
        }

        status
    }
    fn parse(&self, fl: &FlagKey) -> Result<Vec<String>, Errors> {
        let e_key = Errors {
            types: ErrorsTypes::Null,
            value: "Befli: invalid key".to_string(),
        };

        let Some(fl_key) = self.flags.get(&fl.id) else {
            return Err(e_key);
        };

        let e_null = Errors {
            types: ErrorsTypes::Null,
            value: format!("Befli: flag '{}' has a null value", fl_key.name).to_string(),
        };

        let e_none = Errors {
            types: ErrorsTypes::None,
            value: format!("Befli: flag '{}' not in args", fl_key.name).to_string(),
        };

        let e_few = Errors {
            types: ErrorsTypes::Few,
            value: format!("Befli: too few args in flag '{}'", fl_key.name).to_string(),
        };

        if self.args.contains_vec(&self.alias(Alias::Current(fl))) {
            let mut pos: usize = 0;
            let mut val: usize = 0;
            let flags: Vec<String> = self.alias(Alias::All);

            for v in 0..self.args.len() {
                if self.args[v] == fl_key.name || fl_key.alias.contains(&self.args[v].to_string()) {
                    pos = v;
                    val = fl_key.value;
                }
            }

            if fl_key.value == 0 {
                return Err(e_null);
            }

            if pos + fl_key.value >= self.args.len() {
                return Err(e_few);
            }

            match pos {
                0 => return Err(e_none),
                _ => {
                    let mut res: Vec<String> = Vec::new();
                    for v in 1..=val {
                        let f = &self.args[pos + v];
                        if flags.contains(f) == true {
                            return Err(e_few);
                        } else {
                            res.push(f.clone());
                        }
                    }
                    Ok(res)
                }
            }
        } else {
            Err(e_none)
        }
    }
    fn get_pos(&self, fl: &FlagKey) -> Option<usize> {
        let Some(f) = self.flags.get(&fl.id) else {
            return None;
        };

        for i in 0..self.args.len() {
            if &self.args[i].trim() == &f.name {
                return Some(i);
            }
        }

        None
    }
    fn get_bio(&self, fl: &FlagKey) -> Option<&String> {
        if let Some(i) = self.flags.get(&fl.id) {
            Some(&i.bio)
        } else {
            None
        }
    }
    fn gen_help(&mut self, color: Colors) {
        let help = self.add("--help").set_bio("Open help menu").key();

        if self.get_status(&help) {
            println!("Help:\n");
            for (_, i) in &self.flags {
                if i.name != "--help" {
                    let it = i.name.as_str();
                    let mut ali = String::new();
                    if i.alias.len() > 0 {
                        ali.push_str(" (");
                        ali.push_str(&i.alias.join(", "));
                        ali.push(')');
                    }
                    println!(
                        "{}{} — {}",
                        match color {
                            Colors::Blue => it.blue(),
                            Colors::Red => it.red(),
                            Colors::Meta => it.purple(),
                            Colors::Green => it.green(),
                            Colors::Yellow => it.yellow(),
                            Colors::None => it.white(),
                        },
                        match color {
                            Colors::Blue => ali.blue(),
                            Colors::Red => ali.red(),
                            Colors::Meta => ali.purple(),
                            Colors::Green => ali.green(),
                            Colors::Yellow => ali.yellow(),
                            Colors::None => ali.white(),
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
        if let Alias::Current(f) = flag
            && let Some(flag) = self.flags.get(&f.id)
        {
            flags.push(flag.name.clone());
            for v in &flag.alias {
                flags.push(v.clone());
            }
        } else {
            for i in self.flags.values() {
                flags.push(i.name.clone());
                for v in &i.alias {
                    flags.push(v.clone());
                }
            }
        }
        flags
    }
    fn search_subarg(&self, fl: &FlagKey) -> Vec<String> {
        let mut pos: usize = 0;
        let mut path: Vec<String> = Vec::new();

        let flags = self.alias(Alias::All);

        if let Some(f) = self.flags.get(&fl.id) {
            for v in 0..self.args.len() {
                if self.args[v] == f.name {
                    pos = v + f.value;
                }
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

impl Value for Flag {
    fn set_value(&mut self, val: usize) -> &mut Flag {
        self.value = val;
        self
    }

    fn add_alias(&mut self, val: &str) -> &mut Flag {
        self.alias.push(val.to_string());
        self
    }

    fn set_bio(&mut self, val: &str) -> &mut Flag {
        self.bio = val.to_string();
        self
    }
    fn key(&self) -> FlagKey {
        FlagKey {
            id: self.name.clone(),
        }
    }
}
