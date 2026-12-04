# Chapter 6 — Enums and Pattern Matching

**Source:** [Official Rust Book Chapter](https://doc.rust-lang.org/stable/book/ch06-00-enums.html)

## Key Concepts

Enumerations are also refered as `enums`, they allow to define type by enumerating possible variants.

### Defining an Enum

#### Defining an Enum

Enums define a possible set of values, imagine we want to work with IP addresses and we want to define its type. Leaving this to text (or `String`) would leave us in a position where typos start to matter and could have catastrophic outcomes, and here comes handy:

```rust
enum IpAddrKind {
    V4,
    V6,
}
```

#### Enum values

We can create instances of this:

```rust
let four = IpAddrKind::V4;
let six = IpAddrKind::V6;
```

This would become handy because then we could have a function to route some traffic that takes this type of Enum and route, something like:

```rust

fn route(ip_kind: IpAddrKind) {}

route(IpAddrKind::V4);
route(IpAddrKind::V6);
```

We can also store the IP address in a struct named `IpAddr`:


```rust
    enum IpAddrKind {
        V4,
        V6,
    }

    struct IpAddr {
        kind: IpAddrKind,
        address: String,
    }

    let home = IpAddr {
        kind: IpAddrKind::V4,
        address: String::from("127.0.0.1"),
    };

    let loopback = IpAddr {
        kind: IpAddrKind::V6,
        address: String::from("::1"),
    };
```

This struct bundles the address kind and its text. We could represent the same concept with a single enum by putting data directly into each enum value:

```rust
    enum IpAddr {
        V4(String),
        V6(String),
    }

    let home = IpAddr::V4(String::from("127.0.0.1"));

    let loopback = IpAddr::V6(String::from("::1"));
```

We attach data directly to each enum variant, so no extra struct is needed. Variants that hold data act like constructor functions: `IpAddr::V4(...)` creates an `IpAddr` value. A unit variant such as `Quit` is a value without associated data.

We could even have more compelx types, so `V4` now takes a tuple of four integers (four blcoks 0-255), but `V6` is a `String`:

```rust
    enum IpAddr {
        V4(u8, u8, u8, u8),
        V6(String),
    }

    let home = IpAddr::V4(127, 0, 0, 1);

    let loopback = IpAddr::V6(String::from("::1"));
```

Rust itself has its own definition in the standard library to handle IPs, this is (somewhat an abstraction) of how the library hadnles it, we can even pass an entire struc to an enum:

```rust
struct Ipv4Addr {
    // --snip--
}

struct Ipv6Addr {
    // --snip--
}

enum IpAddr {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}
```

We can raelly put other enums inside enums, see this example with four variants:

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}
```

The types are:

- `Quit`: No data associated
- `Move`: Has name fields, like a struct does.
- `Write`: Its a single `String`.
- `ChangeColor`: Includes three `i32` values.

Really having so complex enums is prtty much like declaring a struct, this could be achieved using the struct:

```rust
struct QuitMessage; // unit struct
struct MoveMessage {
    x: i32,
    y: i32,
}
struct WriteMessage(String); // tuple struct
struct ChangeColorMessage(i32, i32, i32); // tuple struct
```

The issue with the above is that we cannot for example ensure these structs (that are somehow related) are under the same type.

There is also a similarity between enum and structs, we can also define `impl`:

```rust
    impl Message {
        fn call(&self) {
            // method body would be defined here
        }
    }

    let m = Message::Write(String::from("hello"));
    m.call();
```


#### The Option Enum

Encodes a very common scenarion: A value could be something, or it could be nothing.

For example you request the first item from a non-empty list, you get a value, but if the list was empty you should get nothing. We should make sure, ideally, at compil etime that all these cases are handled.

The problem with null values is that if you try to use a null value as a not-null value, you’ll get an error of some kind. Because this null or not-null property is pervasive, it’s extremely easy to make this kind of error.

Option is defined in the standard library as:

```rust

enum Option<T> {
    None,
    Some(T),
}
```

`Option<T>` is generic: `T` is a placeholder for the type of value that `Some` can hold. For example, it can be an integer, a character, or another type:

```rust
let some_number = Some(5);
let some_char = Some('e');

let absent_number: Option<i32> = None;
```

`Some(value)` means an optional value is present; `None` means it is absent. `Option<T>` is a different type from `T`, so Rust won’t let us use an `Option<T>` where a plain `T` is required. We must handle the possibility of `None` first, for example with `match`:

```rust
    let x: i8 = 5;
    let y: Option<i8> = Some(5);

    let sum = x + y;
```

We get:

```plaintext
$ cargo run
   Compiling enums v0.1.0 (file:///projects/enums)
error[E0277]: cannot add `Option<i8>` to `i8`
 --> src/main.rs:5:17
  |
5 |     let sum = x + y;
  |                 ^ no implementation for `i8 + Option<i8>`
  |
  = help: the trait `Add<Option<i8>>` is not implemented for `i8`
help: the following other types implement trait `Add<Rhs>`
 --> /rustc/88d9e12ae178fab0fb5cc050a94da85685d449ea/library/core/src/ops/arith.rs:98:8
  |
  = note: `i8` implements `Add`
 ::: /rustc/88d9e12ae178fab0fb5cc050a94da85685d449ea/library/core/src/ops/arith.rs:113:0
  |
  = note: in this macro invocation
 --> /rustc/88d9e12ae178fab0fb5cc050a94da85685d449ea/library/core/src/internal_macros.rs:22:8
  |
  = note: `&i8` implements `Add<i8>`
 ::: /rustc/88d9e12ae178fab0fb5cc050a94da85685d449ea/library/core/src/internal_macros.rs:33:8
  |
  = note: `i8` implements `Add<&i8>`
 ::: /rustc/88d9e12ae178fab0fb5cc050a94da85685d449ea/library/core/src/internal_macros.rs:44:8
  |
  = note: `&i8` implements `Add`
  = note: this error originates in the macro `add_impl` (in Nightly builds, run with -Z macro-backtrace for more info)

For more information about this error, try `rustc --explain E0277`.
error: could not compile `enums` (bin "enums") due to 1 previous error
```

Rust cannot add an `i8` and an `Option<i8>` because they are different types. We need to handle both possibilities and extract the inner `i8` from `Some`, while deciding what to do for `None`.

How can we get `T` out of `Option<T>`? A `match` can handle both `Some(value)` and `None` explicitly.

### The match control flow construct

Similar to `match` and `case` in Python, think of a sorting coin machine that classifies them based on size:

```rust
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}
```

This is quite simple: `match` compares `coin` against each pattern and runs the code for the first one that matches. Each arm is an expression, and the matching arm's result becomes the result of the whole `match`. An arm can do more than return an integer:

```rust
fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("Lucky penny!"); // this is printed but 1 is returend
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}
```

#### Patterns that bind to values

Mach arms can be bind to the parts of the values that match the pattern, so we can extract values out of enum variants. For example if `Quarter` would be different per state and we'd want to differentiate:

```rust
#[derive(Debug)] // so we can inspect the state in a minute
enum UsState {
    Alabama,
    Alaska,
    // --snip--
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}
```

Everytime we see a `Quarter` we want to list the state it comes from:

```rust
fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}!");
            25
        }
    }
}
```

If we called `value_in_cents(Coin::Quarter(UsState::Alaska))`, `coin` would be `Coin::Quarter(UsState::Alaska)`.

#### Matching variants with different payload shapes

The enum definition tells you what pattern shape to use in a `match` arm:

- A variant with **named fields** uses braces and the field names: `Event::Resize { width, height }`.
- A variant with **tuple data** uses parentheses and one binding per value: `Event::Tint(red, green, blue)`.
- A variant with **one tuple value** uses one binding: `Event::Locate(point)`.
- A **unit variant** has no payload, so match its name alone: `Event::Stop`.

For example, with this unrelated enum:

```rust
enum Event {
    Resize { width: u64, height: u64 },
    Locate(Point),
    Repeat(String),
    Tint(u8, u8, u8),
    Stop,
}
```

The pattern on the left of `=>` both identifies the variant and gives names to its stored values. Those names are local to that arm and can be passed to a function or used in its body. The shape and number of bindings must agree with the variant definition. A match must also include every variant.

When a pattern feels confusing, compare it directly with the enum declaration: braces correspond to named fields, parentheses correspond to tuple contents, and no brackets or braces means there is no data to bind. The variable names in the pattern are yours to choose; they do not have to match the field types or the names of variables elsewhere.


#### The Option<T> match pattern

Using `match` we can handle some cases to handle `Option<T>`, given that we don't know the type of `T` or even if it has a value (could be `None`) we might want to act based on this:

```rust
    fn plus_one(x: Option<i32>) -> Option<i32> {
        match x {
            None => None,
            Some(i) => Some(i + 1),
        }
    }

    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
```

We can write a function that takes `Option<i32>` and adds 1, but we check if there is a value.

#### Matches are exhaustive

The function above is not perfect, the arms of `match` mus cove all cases:

```rust
    fn plus_one(x: Option<i32>) -> Option<i32> {
        match x {
            Some(i) => Some(i + 1),
        }
    }
```

This triggers:

```plaintext
$ cargo run
   Compiling enums v0.1.0 (file:///projects/enums)
error[E0004]: non-exhaustive patterns: `None` not covered
 --> src/main.rs:3:15
  |
3 |         match x {
  |               ^ pattern `None` not covered
  |
note: `Option<i32>` defined here
 --> /rustc/88d9e12ae178fab0fb5cc050a94da85685d449ea/library/core/src/option.rs:598:0
 ::: /rustc/88d9e12ae178fab0fb5cc050a94da85685d449ea/library/core/src/option.rs:602:4
  |
  = note: not covered
  = note: the matched value is of type `Option<i32>`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
  |
4 ~             Some(i) => Some(i + 1),
5 ~             None => todo!(),
  |

For more information about this error, try `rustc --explain E0004`.
error: could not compile `enums` (bin "enums") due to 1 previous error
```

Rust requires a `match` to cover every possible case. At runtime, only the first matching arm executes.

#### Cattch-All Patterns and the _ placeholder

Similar to Python as well we want a way to handle all the default cases our match might not have considered:

```rust
    let dice_roll = 9;
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        _ => reroll(),
    }

    fn add_fancy_hat() {}
    fn remove_fancy_hat() {}
    fn reroll() {}
```

This game is very simple, if you get a 3 or a 7 you do something, otherwise you reroll. You could even add just a tuple type on the catch-all:

```rust
    let dice_roll = 9;
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        _ => (),
    }

    fn add_fancy_hat() {}
    fn remove_fancy_hat() {}
```

### Concise Control flow with if let and let ... else

#### Concise Control flow with if let and let ... else

`if let` lets you combine `if` and `let` into a less verbose way to hande values, imagine we have this program:

```rust
    let config_max = Some(3u8);
    match config_max {
        Some(max) => println!("The maximum is configured to be {max}"),
        _ => (),
    }
```

If the value is `Some` we print the value, or nothing, but this could be written as:

```rust
    let config_max = Some(3u8);
    if let Some(max) = config_max {
        println!("The maximum is configured to be {max}");
    }
```

A little like an `if` that checks one case, `if let` is shorter when you care about a particular pattern. It does not require an `else`, and unlike `match`, it does not ensure every other case is handled. Add `else` when you want a fallback.

We can also add `else` to handle the other cases. Here it counts every coin that is not a quarter:

```rust
    let mut count = 0;
    if let Coin::Quarter(state) = coin {
        println!("State quarter from {state:?}!");
    } else {
        count += 1;
    }
```

#### Staying on the Happy Path with let...else

Going to the coins example, imagine w want to also react based on the `UsState` value we could create a method:

```rust
impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
            // -- snip --
        }
    }
}
```

The usual behaviour for this path is return a value after a computation or a default, we can then create this function whre we do a `let ... else`:

```rust
fn describe_state_quarter(coin: Coin) -> Option<String> {
    if let Coin::Quarter(state) = coin {
        if state.existed_in(1900) {
            Some(format!("{state:?} is pretty old, for America!"))
        } else {
            Some(format!("{state:?} is relatively new."))
        }
    } else {
        None
    }
}
```

The issue is that the work is into the body of the `if let` statment, and if the logic gets more complex it will be hard to follow the code. We could also have an early return and then split into two if else blocks:

```rust
fn describe_state_quarter(coin: Coin) -> Option<String> {
    let state = if let Coin::Quarter(state) = coin {
        state
    } else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}
```

`let...else` binds the value when the pattern matches, then continues after the statement. If it does not match, the `else` block must leave the current scope (for example, with `return`):

```rust
fn describe_state_quarter(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}
```

#### Summary

Enums, enumerated values and also the very used `Option<T>` that helps to use the type system to avoid errors. When enums have data inside using `match` or `if let` can be useful.

## Things I Found Interesting

## Questions / Things to Revisit

- When should I use an enum instead of a struct?

  **ELI5:** Use a struct when one value needs several fields together, like a rectangle that always has a width and a height. Use an enum when one value must be exactly one of several alternatives, like a message that is either `Quit`, `Move`, or `Write`. The alternatives can each carry their own data. Enums aren’t “better” than structs; they model a different shape of data.

## Exercises & Code

### Matching enum variants with different payloads

When writing a `match`, check the enum definition and use the same shape for each pattern:

| Enum variant definition | Match pattern shape |
| --- | --- |
| `Resize { width: u64, height: u64 }` | `Message::Resize { width, height }` |
| `Move(Point)` | `Message::Move(point)` |
| `Echo(String)` | `Message::Echo(text)` |
| `ChangeColor(u8, u8, u8)` | `Message::ChangeColor(red, green, blue)` |
| `Quit` | `Message::Quit` |

Braces are used for named fields; parentheses are used for tuple data. Bindings such as `red` and `green` are variable names, not type annotations. The values come from the matched message, so pass those bindings to the corresponding method in the order it expects. End each match arm with a comma.

## Progress

- [x] Read the chapter
- [ ] Complete the exercises
- [x] Write my own notes
- [x] Review unclear concepts
