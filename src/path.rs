use crate::Core;
use crate::FlagKey;
use crate::Flags;
use crate::Value;
use std::{fs, path::PathBuf};

pub type PathGroup = Vec<PathBuf>;

pub trait Path {
    fn search_path(&self) -> PathGroup;
    fn search_subpath(&self, fl: &FlagKey) -> PathGroup;
}

impl Path for Flags {
    fn search_path(&self) -> PathGroup {
        let mut paths: PathGroup = PathGroup::new();
        let args = &self.args;

        let mut flags: Vec<String> = Vec::new();

        for i in &self.flags {
            if i.value > 0 {
                flags.push(i.name.clone());

                for v in &i.alias {
                    flags.push(v.clone());
                }
            }
        }

        let mut val_val: Vec<String> = Vec::new();

        for i in 0..args.len() {
            for f in &self.flags {
                if f.name == args[i] && f.value != 0 {
                    match self.parse(&f.key()) {
                        Ok(val) => {
                            val_val = val;
                        }
                        Err(_) => {}
                    }
                }
            }
            if i != 0 && val_val.contains(&args[i]) == false && fs::exists(&args[i]).unwrap() {
                let p = fs::canonicalize(&args[i]).unwrap();
                paths.push(p.clone());
            }
        }
        paths
    }
    fn search_subpath(&self, fl: &FlagKey) -> PathGroup {
        let mut pos: usize = 0;
        let mut path: PathGroup = PathGroup::new();

        let flags = self.alias(crate::Alias::All);

        for f in 0..self.args.len() {
            if self.args[f] == fl.0 {
                pos = f;
            }
        }

        for f in &self.flags {
            if fl.0 == f.name {
                pos += f.value;
            }
        }

        if pos != 0 {
            for i in pos + 1..self.args.len() {
                if fs::exists(&self.args[i]).unwrap() && flags.contains(&self.args[i]) == false {
                    path.push(PathBuf::from(&self.args[i]));
                } else if flags.contains(&self.args[i]) == true {
                    break;
                }
            }
        }

        path
    }
}
