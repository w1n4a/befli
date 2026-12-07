# Befli

Befli is a minimalistic flag system for rust by w1n4a.
It has three parts: Core, Value and Path. (And error system)

![Befli Image](image.png)

## Core:

### `new` - creates group of flags:
```rust
    use befli::Core;

    fn main() {
        let flags = befli::new(); //new group
    }
```

### `add` - adds flag to group:
```rust
    use befli::Core;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s"); //add flag '-s'
    }
```

### `get` - gets current flag for name:
```rust
    use befli::Core;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s"); //add flag 's'
        flags.get("-s"); //get flag 's' (returns option)
    }
```

### `get_name` - gets name of flag:
```rust
    use befli::Core;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s"); //add flag 's'
        flags.get_name("-s"); //get name flag 's' (returns option)
    }
```

### `get_status` - gets flag status in args:
```rust
    use befli::Core;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s"); //add flag 's'
        flags.get_status("-s"); //get status flag 's' (checks flag in args) (returns bool)
    }
```

### `get_pos` - gets flag position in args:
```rust
    use befli::Core;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s"); //add flag 's'
        flags.get_pos("-s"); //get status flag 's' (checks flag position in args) (returns usize)
    }
```

### `get_bio` - gets bio of flag:
```rust
    use befli::Core;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s"); //add flag 's'
        flags.get_bio("-s"); //get bio flag 's' (returns option)
    }
```

### `gen_help` - generates help menu:
```rust
    use befli::Core;
    use befli::Colors;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s"); //add flag 's'
        flags.gen_help(Colors::Blue); //generate help menu
    }
```

### `alias` - gets aliases of flag:
```rust
    use befli::Core;
    use befli::Alias;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s"); //add flag 's'
        flags.alias(Alias::All); //get aliases (returns vec)
    }
```

### `search_subarg` - gets subargs after flag:
```rust
    use befli::Core;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s"); //add flag 's'
        flags.search_subarg("-s"); //get subargs flag 's' (returns vec)
    }
```

### `parse` - gets count values after flag:
```rust
    use befli::Core;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s"); //add flag 's'

        if flags.get_status("-s") { //check status in args
            let r = flags.parse("-s"); //get values (returns result)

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
        let flags = befli::new(); //new group

        flags.add("-s").set_value(1); //add flag 's' and set value
    }
```

### `clear` - clears flag:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s").clear(); //add flag 's' and clear it
    }
```

### `add_alias` - adds alias for flag:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s").add_alias("--status"); //add flag 's' and add alias
    }
```

### `rem_alias` - removes alias for flag:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s").rem_alias("--status"); //add flag 's' and remove alias
    }
```

### `set_bio` - sets bio for flag:
```rust
    use befli::Core;
    use befli::Value;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s").set_bio("status flag"); //add flag 's' and set bio
    }
```

## Path:

### `search_path` - searches paths in args:
```rust
    use befli::Core;
    use befli::path::Path;

    fn main() {
        let flags = befli::new(); //new group

        flags.search_path(); //search paths in args (returns PathGroup)
    }
```

### `search_subpath` - searches subpaths after flag:
```rust
    use befli::Core;
    use befli::path::Path;

    fn main() {
        let flags = befli::new(); //new group

        flags.add("-s"); //add flag 's'
        flags.search_subpath("-s"); //search subpaths flag 's' (returns PathGroup)
    }
```

## Error System (ErrorTypes) - handling errors:

```rust
    use befli::Core;
    use befli::ErrorsTypes;
    use befli::Value;

    fn main() {
        let mut fl = befli::new();
        fl.add("-p");
        fl.get("-p").set_value(1);

        let i = fl.parse("-p");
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
* Project has **v3.1.0**:
  1. New syntax
  2. Bug fix
  3. New module "path"
  4. Update func
  5. Update `gen_help`


## License
* Project uses **MIT** license
