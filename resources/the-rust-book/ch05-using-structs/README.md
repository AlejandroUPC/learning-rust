# Chapter 5 — Using Structs to Structure Related Data

**Source:** [Official Rust Book Chapter](https://doc.rust-lang.org/stable/book/ch05-00-structs.html)

## Key Concepts

### Defining and instantiating Structs

Structs can be similar to tuples meaning that they hold multiple related values, and also, they can be different type.
But unlike tuples in structs you need to name each piece of data so it's clear what they mean so we don't hav to rely on the order(index) to access data but we can do it by this name (aka attribute).

Structs are defined with the keyword `struct` and it should describe the data it holds, e.g a user:

```rust
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64
}
```

We can create an instance of the struct by specifying concrete values of the attributes and using `key:value` pair, they don't need to be in the same order either:

```rust
fn main() {
    let mut user1 = User {
        active: true,
        username: String::from("foo"),
        email: String::from("foo@foo.com"),
        sign_in_count: 1,
    };
}
```

To get a specific value we can access by adding a dot between the instance and the attribute:

```rust
    user1.email = String::from("bar@bar.com");
```

The whole binding must be mutable (`let mut user1`); Rust does not let us mark only individual fields as mutable.

We can also create a helper function to create instances:

```rust
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username: username,
        email: email,
        sign_in_count:1,
    }
}
```

#### Using the Field Init shorthand

Parameters and names are exactly the same we can use the init shorthand to rewrite `build_user` but we don't need to repeat `username` and `email`:

```rust
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count:1,
    }
}
```
So we don't need to define the attributes on init.

#### Creating instances with struct update syntax

We can create a new instance using most of the values from another instance while changing some fields. These two snippets are alternatives, not code to run one after another. First, the explicit-field version:

```rust
let user2 = User {
    active: user1.active,
    username: user1.username,
    email: String::from("bar@bar.com"),
    sign_in_count: user1.sign_in_count,
};
```
This sets the same fields but changes `email`. We can write the equivalent with `..` syntax:

```rust
// Alternative to the explicit-field version above.
let user2 = User {
    email: String::from("bar@bar.com"),
    ..user1
};
```

The `..user1` syntax fills in fields not explicitly set. It is not an assignment operator. In this example, `username` (a `String`) moves from `user1` into `user2`, while the `Copy` fields are copied. Because `user1` is partially moved, you cannot use the whole `user1` afterward, though you can still use its unmoved `Copy` fields individually.

#### Creating different types with tuple structs

We can also create a type of data that are called tuple structs, they are defined as a struct but they don't have names associated to its atributes but these are just types:

```rust
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

fn main() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
}
```

Unlike normal tuples you are forced to pass the struct type when unpacking:
```rust
let Point(x, y, z) = origin;
```

You can also the using the `.` followed by the index.

#### Defining Unit-Like structs

You can also have struct witout any fields, these are called `unit-like` structs because they are similar to `()`, the unit type mentioned when talking about tuples.

They are useful when you need to implement a traint on some type but you dont have any data you want to stope in that type:

```rust
struct AlwaysEqual;
fn main() {
    let subject = AlwaysEqual;
}
```

#### Ownershing of Struct data

The `User` class and its instances we defined before we used the owned `String` type instead of the slice `&str`. This is a deliberate choice because we want each isntance to own all of its data.

Structs can also store references to data owned by something else, but this adds the concept of lifetimes. Lifetimes ensure that the referenced data stays valid for as long as the struct can be used.

Imagine you want to store references in a struct without specifying lifetimes; this won't work:

```rust
struct User {
    active: bool,
    username: &str,
    email: &str,
    sign_in_count: u64,
}

fn main() {
    let user1 = User {
        active: true,
        username: "someusername123",
        email: "someone@example.com",
        sign_in_count: 1,
    };
}
```

Errors with:

```plaintext
$ cargo run
   Compiling structs v0.1.0 (file:///projects/structs)
error[E0106]: missing lifetime specifier
 --> src/main.rs:3:15
  |
3 |     username: &str,
  |               ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
1 ~ struct User<'a> {
2 |     active: bool,
3 ~     username: &'a str,
  |

error[E0106]: missing lifetime specifier
 --> src/main.rs:4:12
  |
4 |     email: &str,
  |            ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
1 ~ struct User<'a> {
2 |     active: bool,
3 |     username: &str,
4 ~     email: &'a str,
  |

For more information about this error, try `rustc --explain E0106`.
error: could not compile `structs` (bin "structs") due to 2 previous errors
```

### An example Program using Structs

We are writing a simple example that calculates the area of a rectangle:

```rust
fn main() {
    let width1 = 30;
    let height1 = 50;

    println!("The area is {}.", area(width1, height1));
}

fn area(width: u32, height: u32) -> u32 {
    width * height
}
```

This simply outputs:

```plaintext
The area is 1500.
```

It's fine but probably we want the area and the rectangle class tied closer.

#### Refactoring with tuples

We can re-write as tuples:

```rust
fn main() {
    let width1 = 30;
    let height1 = 50;

    // println!("The area is {}.", area(width1, height1));
    let dim = (30, 50);
    println!("The area tuple is {}.", area_tuple(dim));
}

fn area(width: u32, height: u32) -> u32 {
    width * height
}

fn area_tuple(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}

```

The output we get:

```plaintext
The area tuple is 1500.
```

Now the height and width are glued together by a tuple, but still, you could mess up and swap height for width (not critical for area in this case but not ideal).

#### Refactoring with structs

Tying the data and behaviour might be a smart choice here, maybe we can create a struct:

```rust
struct Rectangle {
    height: u32,
    width: u32,
}
fn main() {
    let width1 = 30;
    let height1 = 50;

    // println!("The area is {}.", area(width1, height1));
    let dim = (30, 50);
    //println!("The area tuple is {}.", area_tuple(dim));
    let rect = Rectangle {
        width: 30,
        height: 50,
    };
    println!("The area from struct is {}.", area_rect(&rect));
}

fn area(width: u32, height: u32) -> u32 {
    width * height
}

fn area_tuple(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}

fn area_rect(r: &Rectangle) -> u32 {
    r.width * r.height
}
```

This outputs expectedly:

```plaintext
The area from struct is 1500.
```

#### Adding functionality with derived traits

It;d be great to print also an instance of `Rectangle` to also debug and print some information data, if we just did something like:

```rust
let r = Rectangle {
    width: 50,
    height: 50,
};

println!("It is {r}.");
```

This does not compile:

```plaintext
error[E0277]: `Rectangle` doesn't implement `std::fmt::Display`
```

This is because `println!` is not sure how to represent this data, and whenever tries to print it uses a trait known as `Display`. Because our `Rectangle` does not have his trait it does not know what to do.

If we keep reading we see:

```plaintext
help: the trait `std::fmt::Display` is not implemented for `Rectangle`
  --> src/main.rs:1:1
```

We can ask for `Debug` formatting with `:?`. For example, `println!("Rect is {r:?}.")` requests the `Debug` trait, but this also fails until we implement or derive `Debug`:

```plaintext
error[E0277]: `Rectangle` doesn't implement `Debug`
...
   |                        required by this formatting parameter
   |
```

Rust does include a way to print out debugging data, but we need to derive it:

```rust
#[derive(Debug)]
struct Rectangle {
    height: u32,
    width: u32,
}
fn main() {
    let rect = Rectangle {
        width: 30,
        height: 50,
    };
    println!("The rect is {rect:?}.");
}
```

This prints:

```plaintext
The rect is Rectangle { height: 50, width: 30 }.
```

For larger structs, `{:#?}` prints the debug output in a more readable, multi-line format than `{:?}`.

Note, we can also call a macro `dbg!` which prints some metadata for debugging and prints to `stderr` instead of `stdout` as `println!` does:

```rust
#[derive(Debug)]
struct Rectangle {
    height: u32,
    width: u32,
}
fn main() {
    let rect = Rectangle {
        width: 30,
        height: 50,
    };
    dbg!(&rect);
}
```

This prints more detaield information:

```plaintext
[src/main.rs:19:5] &rect = Rectangle {
    height: 50,
    width: 30,
}
```


We can even debug aroudn expressions, imagine we add a new `scale` dimension and want to check how `width` is computed:

```rust
#[derive(Debug)]
struct Rectangle {
    height: u32,
    width: u32,
}
fn main() {
    let scale = 2;
    let rect = Rectangle {
        width: dbg!(30 * scale),
        height: 50,
    };
    dbg!(&rect);
}
```

This runs fine because `dbg!` prints the expression's value to standard error, then evaluates to that value so it can still be used in the struct initializer:

```plaintext
[src/main.rs:15:16] 30 * scale = 60
[src/main.rs:20:5] &rect = Rectangle {
    height: 50,
    width: 60,
}
```

### Methods

Simila ro functions, `fn` declared and have parameters/returns but they are defiend within a struct context.

#### Methods Syntax

Keeping the `Rectangle` example it would be great if we can define the function tied to the polygon, which kinda makes sense:

```rust
#[derive(Debug)]
struct Rectangle {
    height: u32,
    width: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    let r = Rectangle {
        width: 30,
        height: 30,
    };
    r.area();
    println!("Area is {}", r.area());
}
```

To define a method in the context of a struct we use the `impl` (implementation).

The method `area` takes the parameter `&self`, which is shorthand for `self: &Self`. Within the `impl` block, `Self` is an alias for the type the block is implementing (`Rectangle` here). `&self` means the method borrows the instance that it was called on.

We do not want to take ownership here; we only want to read the instance's data, so the method takes an immutable reference to `Self`.

We can also have methods named as its attributes, but if we don't call it (pass the `()`), its the method:

```rust
impl Rectangle {
    fn width(&self) -> bool {
        self.width > 0
    }
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    if rect1.width() {
        println!("The rectangle has a nonzero width; it is {}", rect1.width);
    }
}
```

Often but not always we gave methods and fields the same name if we want it to only return the value of the field and nothing else (getters).

#### Wheres the -> Operator?

In C and C++, you use `.` to call a method on an object directly, and `->` to call a method through a pointer (as shorthand for dereferencing first).

So if `object` is a pointer, `object->something()` is similar to `(*object).something()`.

Rust does not use `->` for method calls through references. Instead, method-call syntax uses automatic referencing and dereferencing. Rust does use `->` in function signatures to introduce a return type, such as `fn area(&self) -> u32`.

When we call a method with `object.something()`, Rust automatically borrows or dereferences the receiver as needed to match the method's `self` parameter. For example, these are equivalent when `distance` takes `&self`:

```rust
p1.distance(&p2);
(&p1).distance(&p2);
```
The first one is much cleaner, automatic referencing works because method a clear received (the type of self). Rust can figure out wheter the method is reading (`&self`), mutaating(`&mut self)` or consuming (`self`).


#### Methods with more parameters

We can also have methods that accepts more paramters, e.g if a rectangle fits into another:

```rust
#[derive(Debug)]
struct Rectangle {
    height: u32,
    width: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

fn main() {
    let r1 = Rectangle {
        width: 30,
        height: 50,
    };

    let r2 = Rectangle {
        width: 10,
        height: 40,
    };

    let r3 = Rectangle {
        width: 60,
        height: 45,
    };

    println!("Can r1 hold r2? {}", r1.can_hold(&r2));
    println!("Can r1 hold r3? {}", r1.can_hold(&r3));
}
```

This outputs:

```plaintext
Can r1 hold r2? true
Can r1 hold r3? false
```

#### Associated functions

Functions defined under `impl` are called associated functions because they are  asssociated with the type named after `impl`. We can defien also associated functions that don't have `self` (and hence aren't methods), this is because we don't need to use any data internally from the instance. We have used some of these functions like `String::from`.

Usually associated functions are returning a new instance of the class (think of `@classmethod` decorator for Python), these are often called `new` but isnt a special name built into the language, looks like this:

```rust
impl Rectangle {
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}
```

To call this functions we do like `Rectangle::square(3)`.

#### Multiple impl blocks

We can define multiple impl blocks:

```rust
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}
```

There is no reason to do this for these methods, but there are a case which multiple `impl` might be useful in chapter 10.

#### Summary

Structs are useful to create custom types that provide meaning to our domain. You can keep associated pieces of data connected and make your code clear.


## Things I Found Interesting

## Questions / Things to Revisit

- I’m not sure I fully understand the `->` operator part.

  **ELI5:** In C and C++, `pointer->method()` is shorthand for “follow this pointer, then call the method.” Rust method calls use a dot either way: `value.method()`. Rust automatically borrows or dereferences the value to fit the method’s receiver (`self`, `&self`, or `&mut self`). Rust still uses `->` in function signatures to mark a return type, as in `fn area(&self) -> u32`.

## Exercises & Code

## Progress

- [x] Read the chapter
- [x] Complete the exercises
- [x] Write my own notes
- [x] Review unclear concepts
