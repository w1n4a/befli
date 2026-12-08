# Befli

Befli is a minimalistic flag system for rust by w1n4a.
It has three parts: Core, Value and Path. (And error system)
It uses `FlagKey` for safe work with flags.

![Befli Image](image.png)

## Core:

### `new` - creates group of flags:
```rust
    use befli::Core;

    fn main() {
        let mut flags = befli::new(); //new group
    }
```

### `add` - adds flag to group:
```rust
    use befli::Core;

    fn main() {
        let mut flags = befli::new(); //new group

        flags.add("-s"); //add flag '-s'
    }
```

### `get` - gets current flag for key:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let mut flags = befli::new(); //new group

        let s = flags.add("-s").key(); //add flag 's' and get key
        flags.get(&s); //get flag 's' (returns option)
    }
```

### `get_name` - gets name of flag:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let mut flags = befli::new(); //new group

        let s = flags.add("-s").key(); //add flag 's' and get key
        flags.get_name(&s); //get name flag 's' (returns option)
    }
```

### `get_status` - gets flag status in args:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let mut flags = befli::new(); //new group

        let s = flags.add("-s").key(); //add flag 's' and get key
        flags.get_status(&s); //get status flag 's' (checks flag in args) (returns bool)
    }
```

### `get_pos` - gets flag position in args:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let mut flags = befli::new(); //new group

        let s = flags.add("-s").key(); //add flag 's' and get key
        flags.get_pos(&s); //get status flag 's' (checks flag position in args) (returns usize)
    }
```

### `get_bio` - gets bio of flag:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let mut flags = befli::new(); //new group

        let s = flags.add("-s").key(); //add flag 's' and get key
        flags.get_bio(&s); //get bio flag 's' (returns option)
    }
```

### `gen_help` - generates help menu:
```rust
    use befli::Core;
    use befli::Value;
    use befli::Colors;

    fn main() {
        let mut flags = befli::new(); //new group

        flags.add("-s").set_bio("status flag"); //add flag 's' with bio
        flags.gen_help(Colors::Blue); //generate help menu
    }
```

### `alias` - gets aliases of flag:
```rust
    use befli::Core;
    use befli::Value;
    use befli::Alias;

    fn main() {
        let mut flags = befli::new(); //new group

        let s = flags.add("-s").key(); //add flag 's' and get key
        flags.alias(Alias::All); //get all aliases (returns vec)
        flags.alias(Alias::Current(&s)); //get aliases for flag 's' (returns vec)
    }
```

### `search_subarg` - gets subargs after flag:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let mut flags = befli::new(); //new group

        let s = flags.add("-s").key(); //add flag 's' and get key
        flags.search_subarg(&s); //get subargs flag 's' (returns vec)
    }
```

### `parse` - gets values after flag:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let mut flags = befli::new(); //new group

        let s = flags.add("-s").key(); //add flag 's' and get key

        if flags.get_status(&s) { //check status in args
            let r = flags.parse(&s); //get values (returns result)

            match r {
                Ok(val) => { /* your code */}
                Err(err) => { /* handle error */}
            }
        }
    }
```

## Value:

### `set_value` - sets count values after flag:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let mut flags = befli::new(); //new group

        flags.add("-s").set_value(1); //add flag 's' and set value
    }
```

### `add_alias` - adds alias for flag:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let mut flags = befli::new(); //new group

        flags.add("-s").add_alias("--status"); //add flag 's' and add alias
    }
```

### `set_bio` - sets bio for flag:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let mut flags = befli::new(); //new group

        flags.add("-s").set_bio("status flag"); //add flag 's' and set bio
    }
```

### `key` - gets key of flag:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let mut flags = befli::new(); //new group

        let s = flags.add("-s").key(); //add flag 's' and get key (returns FlagKey)
    }
```

## Path:

### `search_path` - searches paths in args:
```rust
    use befli::Core;
    use befli::path::Path;

    fn main() {
        let mut flags = befli::new(); //new group

        flags.search_path(); //search paths in args (returns PathGroup)
    }
```

### `search_subpath` - searches subpaths after flag:
```rust
    use befli::Core;
    use befli::Value;
    use befli::path::Path;

    fn main() {
        let mut flags = befli::new(); //new group

        let s = flags.add("-s").key(); //add flag 's' and get key
        flags.search_subpath(&s); //search subpaths flag 's' (returns PathGroup)
    }
```

## Error System (ErrorTypes) - handling errors:

```rust
    use befli::Core;
    use befli::ErrorsTypes;
    use befli::Value;

    fn main() {
        let mut fl = befli::new();
        let p = fl.add("-p").set_value(1).key();

        let i = fl.parse(&p);
        match i {
            Ok(v) => println!("Ok: {:?}", v),
            Err(v) => match v.types {
                ErrorsTypes::Null => println!("Error: Null"), //example
                ErrorsTypes::Few => println!("Error: Few"), //example
                ErrorsTypes::None => println!("Error: None"), //example
            },
        }
    }

```

## Version
* Project has **v4.0.0-keys**:
  1. New type `FlagKey`
  2. New func `key`
  3. Update Core and Path
  4. Delete `clear` and `rem_alias`


## License
* Project uses **MIT** license
