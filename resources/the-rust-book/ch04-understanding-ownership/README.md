# Chapter 4 — Understanding Ownership

**Source:** [Official Rust Book Chapter](https://doc.rust-lang.org/stable/book/ch04-00-understanding-ownership.html)

## Key Concepts

Rust's ownership system helps make memory-safe programs without a garbage collector. This chapter introduces ownership, borrowing, slices, and how Rust manages values in memory.

### What is ownership?

Ownership is a set of rules for managing memory in Rust programs. Some languages use garbage collection; others require programmers to allocate and free memory explicitly. Rust uses a third approach: ownership rules checked by the compiler. If code violates these rules, compilation fails; the compiler itself does not crash.

#### The Stack and the Heap

Some langauges don't make you think about the stack and heap, btu systems programming like Rust might be important and affect some decissions you take.

Both are parts of the memory available to your code durnig runtime, but they are differently structured.

The stack stores values in the order it gets them and removes them in the opposite order (LIFO), like a stack of plates. Adding is called pushing onto the stack; removing is called popping. In this model, values stored directly on the stack must have a known, fixed size. Data with a size unknown at compile time or that can change at runtime is generally stored on the heap, with a fixed-size pointer or descriptor stored on the stack.


The heap is less organized: you request space, and the allocator finds an available region and returns a pointer to it. Because a pointer has a known, fixed size, it can be stored on the stack; to access the heap data, the program follows that pointer. Think of being seated at a restaurant: the host finds a table that fits your group and can direct someone who arrives later to it.

Pushing into the stack is much faster as we don't have to search for space, it's always top of the sack. Allocating data in the heap is more work as we need to search and perform some bookkeeping to update the state of the heap and be prepared for the next allocation.


Accessing is also usually slower, you have to follow the pointer. Processor nowadays are faster and jumpe around less in memory when looking for data, think a waiter instead of going table by table picking up orders goes running from table to table keeping track and organizing individual plates, would be a mess, so the processor usually does a better job if it works closer on data that's closer to toher data (like in the stack).

When your code calls a function, the values passed into the function (parameters, even pointers to the heap) and its local variables are pushed into the stack, when the function its over the results are popped off the stack.

Ownrship tries to adress the probllems of tracking what parts of the code are on the heap, minimizing duplicated data on the heap and cleaning up unsued data on the heap.

#### Ownership Rules

- Each value in Rust has an owner.
- There can be one owner at a time.
- When the owner goes out of scope, the value will be dropped.

#### Variable scope

We can start looking at ownership by understanding the scope of a variable:

```rust
let s = "hello";
```

Here `s` makes reference to a literal string, hardcoded int otext and it's valid since it's declared until the end of our scope, if we had something like:

```rust
{                   // s is not yet valid here
    let s = "hello" // s starts being valid
    // do whatever wtih s
} // scope is now here over s is no loner valid.
```

#### The String type

The types we saw until now are known size and could be stored and popped from the stack when their scope is over, but we want to look at data that might be stored in the heap, and this is the `String` type, we'll focus on the part that has to do with ownershop but there are other complex data types that also apply the ownership concepts.

Strings as literals is a hardcoded value in our program, they are convenient but not suitable for every case we want to use text, because they are immutable.
Also, not every string value can be known when we write our code (e.g. user input); that's why Rust has the `String` type, which owns a heap buffer that can hold text whose size is unknown at compile time.

You can declare a `String` from a literal:

```rust
let s = String::from("hello");
```

This kind of string can be mutated:

```rust
let mut s = String::from("hello");
s.push_str(", world!"); // adds after
```

Why can a `String` be mutated while a string literal cannot? This is explained by how these two types deal with memory.

#### Memory And Allocation

Because for string literals we know the contents at compile time and they are immutable, they are fast and efficient.
For `String` to support mutability we need to allocate then the data in the heap as it might change during program runtime, this means:

- The memory must be requested from the memory allocator at runtime.
- We need a way to return the memory when we're done with `String`.

The first step is done when we call `String::from`, it requests the memory it needs automatically.

The second part is different in languages with garbage collectors: the collector tracks which allocated values are still reachable and reclaims unreachable memory, so programmers usually do not free it manually.
But in most languages without GC we need to take care about it and liberate it, but it's hard: If we forget we waste memory, if we do it too early we will have an invalid variable and if we do it twice it bugs too. We need to match a single `allocate` and `free` pair.

In Rust, an owned value is dropped when its owner goes out of scope. Rust calls a function named `drop`, where a type such as `String` can release its resources. This pattern of managing resources at the end of their lifetime is called Resource Acquisition Is Initialization (RAII); it is also used in C++.

And as simpel as it looks now, it can get tricky and change the way you think and write code.

##### Variable and Data interacting with Move

Multiple variables can interact with the same data in different ways, for example:

```rust
let x = 5;
let y = x;
```

Now we have a copy of the value in `x` and it's binded to `y`, and because integers are values with a known fixed size these are pushed to the stack.

Now for `String`:

```rust
let s1 = String::from("hello");
let s2 = s1;
```

One could think the code looks exatly the same, that `s2` holds a copy of `s1`, but that's not what happens.

First, we need to udnerstand that `String` is made up of three parts:

- The pointer to the memory.
- The length: How much memory is using right now (capped at capacity).
- The capacity: Total amount of memory it can use.

```plaintext
             Stack                              Heap
      +------------------+              +-------+-------+-------+-------+-------+
s1 -> | pointer ---------+------------> | [0] h | [1] e | [2] l | [3] l | [4] o |
      | length:   5      |              +-------+-------+-------+-------+-------+
      | capacity: 5      |
      +------------------+
```

The `String`'s pointer, length, and capacity are stored together in its value (on the stack in this example); the string's bytes live in the heap allocation.

For `let s2 = s1`, ownership of the small `String` value moves to `s2`; the heap allocation stays where it is, so the string bytes are not copied. This shallow-copy picture shows why it would be unsafe if both records remained valid owners. Rust's actual move makes `s1` unusable, as described below.

```rust
         Stack                                                Heap
      +------------------+                     +-------+-------+-------+-------+-------+
s1 -> | pointer ---------+-------------------->| [0] h | [1] e | [2] l | [3] l | [4] o |
      | length: 5        |                     +-------+-------+-------+-------+-------+
      | capacity: 5      |                            ^
      +------------------+                            |
                                                      |
                                                      |
                                                      |
      +------------------+                            |
s2 -> | pointer ---------+----------------------------+
      | length: 5        |
      | capacity: 5      |
      +------------------+
```

What it is definietely not happening is the following:

```rust
                 Stack                                      Heap
      +--------------------+                    +-------+-------+-------+-------+-------+
s1 -> | pointer -----------+------------------->| [0] h | [1] e | [2] l | [3] l | [4] o |
      | length:   5        |                    +-------+-------+-------+-------+-------+
      | capacity: 5        |
      +--------------------+

      +--------------------+                    +-------+-------+-------+-------+-------+
s2 -> | pointer -----------+------------------->| [0] h | [1] e | [2] l | [3] l | [4] o |
      | length:   5        |                    +-------+-------+-------+-------+-------+
      | capacity: 5        |
      +--------------------+
```

This would make the operation be very expensive and the heap could get out of control really fast.

If Rust let both `s1` and `s2` remain valid owners in the previous example:

```rust
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s1}, world!");
```

Both variables would try to free the same allocation when they went out of scope. This is a double-free error and can cause memory corruption or security vulnerabilities. Rust prevents this case by invalidating `s1` when its value moves to `s2`.

To handle this rust after the line `let s2 = s1`  considers `s1` no longer valid, and won't free anything when `s1` goes out of scope.

If we were to run this snippet:

```rust
let s1 = String::from("hello");
let s2 = s1;

println!("{s1}, world!");
```

This would not work and we'd get an error on compile:

```plaintext
  |
2 |     let s1 = String::from("hello");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |
5 |     println!("{s1}, world!");
  |                ^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let s2 = s1.clone();
  |                ++++++++
```

Here is when we introduce the terms shallow copy an deep copy. The first is the copying of the pointer, capacity and length  without actually copying the data.
But because rust also invalidates the first variable, instead of a shallwo copy its a move. Basically the content of the data will be kept on `s2` and `s1` pointer is no longer valid.

When `s2` goes out of scope, its heap allocation is freed (unless ownership has been moved again). Rust does not automatically deep-copy heap-owning values; assigning a non-`Copy` value moves it instead.


##### Scope and Assignment

The inverse of this is true relationship between scoping, ownership and memory being freed via the `drop` function; when you assign a new value to an existing variable rust will call `drop` on the memory holding the original value immediately:


```rust
let mut s = String::from("hello");
s = String::from("ahoy");

println!("Hello {s}");
```

Basically the pointer points to `ahoy`:

```plaintext
             Stack                                      Heap
      +------------------+                    +-------+-------+-------+-------+
s  -> | pointer ---------+------------------->| [0] a | [1] h | [2] o | [3] y |
      | length:   4      |                    +-------+-------+-------+-------+
      | capacity: 4      |
      +------------------+

                                             +-------+-------+-------+-------+-------+
                                             | [0] h | [1] e | [2] l | [3] l | [4] o |
                                             +-------+-------+-------+-------+-------+
                                               FREED — the old "hello" allocation
```


##### Variable and Data Interacting with Clone

If we really want an independent copy of the data, we can use the `clone` method. For a `String`, this copies the heap contents into a separate allocation, which uses additional memory and can take time.

```rust
let s1 = String::from("hellow");
let s2 = s1.clone();

println!("Helo {s1} and {s2}");
```


##### Stack-Only data: copy

There is a small wrinkle tho, before when we declared an `String` on `s1` and assigned the same variable to `s2` we got an error, what happens if we do the following with integers?

```rust

let x = 5;
let y = x;

println!("Hello {x} and {y}");
```
This contradicts that we have learned, we don't have to call clone and `x` is still valid and wasn't moved into `y`. This is because tupes like integers have a known size at compile time and they are stored on the stack, so copies of the values are quick to make. There is no difference here between deep and shallow copy.

Rust has a marker trait called `Copy`. If a type implements `Copy`, assigning or passing its value copies it, so the original remains usable. Whether a type is `Copy` is determined by its type and fields, not simply by whether it is stored on the stack; types that need custom cleanup through `Drop` cannot implement `Copy`.

But at the same time rust will noet let us annottate with `Copy` if any of the parts of that type itself has implemented the `Drop` trait. If the type need something special to happen when the value goes out of scope and then we add `Copy` trait we get a compile error.

Simple scalar types such as integers, booleans, floating-point numbers, and `char` implement `Copy`. Tuples (and other compound types) can also implement `Copy` if all their fields do. Types such as `String`, which own heap allocations, are not `Copy`.

#### Ownership and functions

The process of passing a value to a function is simialr to the one when assinging a value  to a variable; when we pass the valu to a function it will either move or copy just as assignment does, the following snippet explains:

```rust
fn main() {
    let s = String::from("hello");  // s comes into scope

    takes_ownership(s);             // s's value moves into the function...
                                    // ... and so is no longer valid here

    let x = 5;                      // x comes into scope

    makes_copy(x);                  // Because i32 implements the Copy trait,
                                    // x does NOT move into the function,
                                    // so it's okay to use x afterward.

} // Here, x goes out of scope, then s. However, because s's value was moved,
  // nothing special happens.

fn takes_ownership(some_string: String) { // some_string comes into scope
    println!("{some_string}");
} // Here, some_string goes out of scope and `drop` is called. The backing
  // memory is freed.

fn makes_copy(some_integer: i32) { // some_integer comes into scope
    println!("{some_integer}");
} // Here, some_integer goes out of scope. Nothing special happens.
```

If we tried to call `s` after the `takes_ownership` it would throw a compile-time error.

#### Return Values and Scope

Returning values can also transfwer ownership, as explained in the snippet:

```rust
fn main() {
    let s1 = gives_ownership();        // gives_ownership moves its return
                                       // value into s1

    let s2 = String::from("hello");    // s2 comes into scope

    let s3 = takes_and_gives_back(s2); // s2 is moved into
                                       // takes_and_gives_back, which also
                                       // moves its return value into s3
} // Here, s3 goes out of scope and is dropped. s2 was moved, so nothing
  // happens. s1 goes out of scope and is dropped.

fn gives_ownership() -> String {       // gives_ownership will move its
                                       // return value into the function
                                       // that calls it

    let some_string = String::from("yours"); // some_string comes into scope

    some_string                        // some_string is returned and
                                       // moves out to the calling
                                       // function
}

// This function takes a String and returns a String.
fn takes_and_gives_back(a_string: String) -> String {
    // a_string comes into
    // scope

    a_string  // a_string is returned and moves out to the calling function
}
```

The ownership of variables is teh same patter neverytime: Assignign a value to another variable moves it; when a variable that includes data on the heap goes out of scope the value is cleaned up by `drop` unless the data has been moved to another variable.

Taking and returning ownership can be tedious on every function, what if we want to let a funtction use a value but not take ownership?

Rust let us return multiple values using a tuple, so we can take the argument we pass to the function and return it together what we wanted to compute. So in this example
`s1` is given back (besides the length) to `s2`:

```rust
fn main() {
    let s1 = String::from("hello");

    let (s2, len) = calculate_length(s1);

    println!("The length of '{s2}' is {len}.");
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len(); // len() returns the length of a String

    (s, length)
}
```

### References and Borrowing

The tuple example was cumbersome because it moved the `String` into the function and then returned it. Instead, we can pass a reference to the `String`. A reference is pointer-like: it lets us access a value owned by another variable without taking ownership. Unlike a raw pointer, a reference in safe Rust is guaranteed to point to a valid value of the right type for the reference's lifetime.

The tuple example with a reference:

```rust
fn main() {
    let s1 = String::from("hello");

    let len = calculate_length(&s1);

    println!("The length of '{s1}' is {len}.");
}

fn calculate_length(s: &String) -> usize {
    s.len()
}
```

This is what happens in the memory:

```plaintext
                Stack                                  Heap
      +--------------------------+
      | s: reference to String ---+------+
      +--------------------------+      |
                                          v
      +--------------------------+     +-------+-------+-------+-------+-------+
s1 -> | String: pointer ----------+---->| [0] h | [1] e | [2] l | [3] l | [4] o |
      |       length:   5        |     +-------+-------+-------+-------+-------+
      |       capacity: 5        |
      +--------------------------+
```

> Note the opposite of recerence is derefernce and used with `*` instead of the `&` opretator and its studied later on.

The scope in wihchi the variable `s` is valid, even if a reference, is is valid as any function parameeters scope, just that whatever it is pointing to its not droped when `s` stops being used or out of scope, because `s` doesnt have ownership.

The act of creating a reference is called borrowing, now what happens if we try to modify while borrowing?

```rust
fn main() {
    let s = String::from("hello");
    change(&s);

}

fn change(some_string: &String) {
    some_string.push_str(", world");
}
```

We will get a compile error:

```plaintext
$ cargo run
   Compiling ownership v0.1.0 (file:///projects/ownership)
error[E0596]: cannot borrow `*some_string` as mutable, as it is behind a `&` reference
 --> src/main.rs:8:5
  |
8 |     some_string.push_str(", world");
  |     ^^^^^^^^^^^ `some_string` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
7 | fn change(some_string: &mut String) {
  |                         +++

For more information about this error, try `rustc --explain E0596`.
error: could not compile `ownership` (bin "ownership") due to 1 previous error
```

References, like variables are immutabel by default.

#### Mutable references

It could be that sometimes we want references to be able to mutate, we can pass also the `&mut` argument, similar to assignment to let this work, but also the variable must be set to `mut`:

```rust
fn main() {
    let mut s = String::from("hello");

    change(&mut s);
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}
```

There is a big restriction on mutable references: while a mutable borrow is active, there can be no other active references to that value. This code will fail:

```rust
    let mut s = String::from("hello");

    let r1 = &mut s;
    let r2 = &mut s;

    println!("{r1}, {r2}");
```

With the following error:

```plaintext
$ cargo run
   Compiling ownership v0.1.0 (file:///projects/ownership)
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> src/main.rs:5:14
  |
4 |     let r1 = &mut s;
  |              ------ first mutable borrow occurs here
5 |     let r2 = &mut s;
  |              ^^^^^^ second mutable borrow occurs here
6 |
7 |     println!("{r1}, {r2}");
  |                -- first borrow later used here

For more information about this error, try `rustc --explain E0499`.
error: could not compile `ownership` (bin "ownership") due to 1 previous error
```

This prevention of creating multiple mutable references of the same data is, among others, to avoid data races on compile time. A data race can be understood t oa race condition that happens when these three behaviours ocurr:

- Two or more pointers access the same data at the same time.
- At least one of th pointers is being used to write the data.
- There's no mechanisms being used to syncronize access to the data.

Rust also prevents an immutable reference and a mutable reference from being used at the same time. This example illustrates the conflict:

```rust
    let mut s = String::from("hello");

    let r1 = &s;
    let r2 = &s;
    let r3 = &mut s;

    println!("{r1}, {r2}, and {r3}");
```

Triggers on compile:

```plaintext
$ cargo run
   Compiling ownership v0.1.0 (file:///projects/ownership)
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
 --> src/main.rs:6:14
  |
4 |     let r1 = &s; // no problem
  |              -- immutable borrow occurs here
5 |     let r2 = &s; // no problem
6 |     let r3 = &mut s; // BIG PROBLEM
  |              ^^^^^^ mutable borrow occurs here
7 |
8 |     println!("{r1}, {r2}, and {r3}");
  |                -- immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `ownership` (bin "ownership") due to 1 previous error
```

The borrow of `s` by `r1` and `r2` lasts through their last use in the first `println!`. After that, those immutable borrows no longer prevent a mutable borrow. The variables may still be in lexical scope, but their borrows are no longer active:

```rust
    let mut s = String::from("hello");

    let r1 = &s; // no problem
    let r2 = &s; // no problem
    println!("{r1} and {r2}");
    // Variables r1 and r2 will not be used after this point.

    let r3 = &mut s; // no problem
    println!("{r3}");
```

#### Dangling references

In languages with pointers and references it's easy to mes up and create a dangling pointer, a pointer that points to a memory location that has been given to something else, by freeing some memory but keeping the pointer to that memoery.

Rust guarantees that there will never be dangling references, if you have reference to some data the compiler will ensure that the data will not go out of scope before that reference to the data does.

If we try to create a dangling reference:

```rust
fn main() {
    let reference_to_nothing = dangle();
}

fn dangle() -> &String {
    let s = String::from("hello");

    &s
}
```

Here `s` dies out of the scope of the function `dangle` but we try to pass a return a pointer so we are met with the following compiler error:

```plaintext
$ cargo run
   Compiling ownership v0.1.0 (file:///projects/ownership)
error[E0106]: missing lifetime specifier
 --> src/main.rs:5:16
  |
5 | fn dangle() -> &String {
  |                ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: consider using the `'static` lifetime, but this is uncommon unless you're returning a borrowed value from a `const` or a `static`
  |
5 | fn dangle() -> &'static String {
  |                 +++++++
help: instead, you are more likely to want to return an owned value
  |
5 - fn dangle() -> &String {
5 + fn dangle() -> String {
  |

For more information about this error, try `rustc --explain E0106`.
error: could not compile `ownership` (bin "ownership") due to 1 previous error
```

This has to do with lifetimes (explainted later on), but the message is clear:

```plaintext
this function's return type contains a borrowed value, but there is no value
for it to be borrowed from
```

#### The rules of References

Recap:

- At any given time, you can have either one mutable reference or any number of immutable references to a value, but not both at once.
- References must always be valid.


### The Slice Type

Slice lets you referenc a contiguous sequence of elements in a collection, is a kind of reference so it does not have any ownership.

We can do an exercise to better understand slices if we try to create a function that takes a string separated by words and returns the first word, otherwise the entire string if we have no spaces (its already a word).

For this introductory example, we can scan the string's bytes for the ASCII space and return its byte index, or the string's byte length if there is no space. A Rust `String` is UTF-8 encoded, so it is not generally an array of one-byte characters; the Book assumes ASCII for this example.

We can do something like this:

```rust
fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes();
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }
    s.len()
}
```

Now if we analyze the lines of our function, we take a reference to a `String`; we only need to inspect it, not take ownership or modify it.

We then convert to bytes and iterate with the index and unpack the iteration and run the check, if we find a space we return early otherwise the length.

But see this case:

```rust
fn main() {
    let mut s = String::from("hello world");

    let word = first_word(&s); // word will get the value 5

    s.clear(); // this empties the String, making it equal to ""

    // word is still the valid usize value 5, but it is now a stale index:
    // s is empty, so 5 no longer identifies the first word in s.
}
```

Because we are returning an integer, we are decoupling the value from the actual string. After clear the `s` is empty but the variable `word` that was initially the length of `s` still is `5`.


#### String Slices

A string slice is a reference to a contiguous sequence of elements in a `String`, looks something like this:

```rust
    let s = String::from("hello world");

    let hello = &s[0..5];
    let world = &s[6..11];
```

It specifies a reference from the inclusive `starting_index` up to (but not including) `ending_index`. Here is a memory sketch:

```plaintext
Stack                                                     Heap
+-------------------------+               +------+------+------+------+------+------+------+------+------+------+------+
| s: String               |               | [0] h| [1] e| [2] l| [3] l| [4] o| [5]  | [6] w| [7] o| [8] r| [9] l|[10] d|
| pointer ----------------+-------------->|      |      |      |      |      |      |      |      |      |      |      |
| length: 11              |               +------+------+------+------+------+------+------+------+------+------+------+
| capacity: 11            |                                                        ^
+-------------------------+                                                        |
                                                                                   |
+-------------------------+                                                       |
| word: string slice      |                                                       |
| pointer ----------------+-------------------------------------------------------+
| length: 5               |
+-------------------------+
```

There are some syntaxing tricks aroudn slices, if you want from start to certain position you can just do `[..n]` by skipping the first number, the same way around if you want from a position to the end just do `[n..]` or the entire `[..]`.


Now, instead of passing the index of the first space, we can use slices on the string to return actual words:

```rust
fn first_words_slicy(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}
```

This prints (first line is old, scond is new):

```plaintext
Do 5
Wooow hello
```

If we do like before, where the returned value was unlinked from the actual string (we would still have the value after clearing `s`), if we pass slices we get a compile error:


```rust
fn main() {
    let mut s = String::from("hello world");

    let word = first_word(&s);

    s.clear(); // error!

    println!("the first word is: {word}");
}
```
We get:

```plaintext
$ cargo run
   Compiling ownership v0.1.0 (file:///projects/ownership)
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:18:5
   |
16 |     let word = first_word(&s);
   |                           -- immutable borrow occurs here
17 |
18 |     s.clear(); // error!
   |     ^^^^^^^^^ mutable borrow occurs here
19 |
20 |     println!("the first word is: {word}");
   |                                   ---- immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `ownership` (bin "ownership") due to 1 previous error
```


#### String Literals as slices

String literals are stored inside the binary, now that we know about slices we can understand also string literals; when we do:

```rust
let s = "Hello world";
```

The type of `s` here is `&str`: a string slice referring to the literal's contents in the program binary. The literal is immutable, so this is an immutable reference. (`&s` would instead take a reference to the variable `s`.)

#### String Slices as parameters

We can even improve our function, now that we know that we can take slices from literal strings or `String`, we can change the signature:

```rust
fn first_word_slicy(s: &String) -> &str {
```

An experienced rustean would write:
```rust
fn first_word_slicy(s: &str) -> &str {
```

Because we could use the same function on both `&String` and `&str`; because if we have a string slice we can pass that directly, but if we have a `String` we can just pass a slice of the `String` or a reference to the `String`, which makes our code and function signature more flexible.

We can define a funtion to take a string slice instead of a reference to a `String` making our API more general and not losing functionality:

```rust
fn main() {
    let my_string = String::from("hello world");

    // `first_word` works on slices of `String`s, whether partial or whole.
    let word = first_word(&my_string[0..6]);
    let word = first_word(&my_string[..]);
    // `first_word` also works on references to `String`s, which are equivalent
    // to whole slices of `String`s.
    let word = first_word(&my_string);

    let my_string_literal = "hello world";

    // `first_word` works on slices of string literals, whether partial or
    // whole.
    let word = first_word(&my_string_literal[0..6]);
    let word = first_word(&my_string_literal[..]);

    // Because string literals *are* string slices already,
    // this works too, without the slice syntax!
    let word = first_word(my_string_literal);
}
```

#### Other slices

Consider the array:

```rust
let a = [1, 2, 3, 4, 5];
```

We can also treat it as slices such as:

```rust
let slice = &a[1..3];

assert_eq!(slice, &[2, 3]);
```

### Summary

The concept of ownership, borrowing and slices to ensure mem safety at compile time.

## Things I Found Interesting

## Questions / Things to Revisit

- Stack-only `Copy` concepts

  **ELI5:** Small, simple values such as integers can be copied when assigned or passed to a function, so the original remains usable. `String` is not `Copy`: it owns heap memory, so assigning it moves ownership instead. “Stack-only” is a useful shortcut, but the actual rule is whether the type implements `Copy`.

- How references relate to moves and copies in assignments and function calls

  **ELI5:** Passing a `String` by value gives its ownership to the function, so the caller can’t use it afterward unless the function returns it. Passing `&String` lends access without giving away ownership. A `Copy` value, such as an integer, is copied into the function, leaving the caller’s value usable.

- Slice and range boundaries: which end is included?

  **ELI5:** In a range like `2..5`, the start (`2`) is included and the end (`5`) is excluded, so it covers indices 2, 3, and 4. `2..=5` includes both ends. For a slice like `&items[2..5]`, that means the same indices; with strings, slice boundaries must also land on valid UTF-8 character boundaries.

## Exercises & Code

## Progress

- [x] Read the chapter
- [x] Complete the exercises
- [x] Write my own notes
- [x] Review unclear concepts
