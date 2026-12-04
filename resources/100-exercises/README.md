# 100 Exercises To Learn Rust

**Official resource:** [100 Exercises To Learn Rust](https://rust-exercises.com/100-exercises/)

A self-paced, hands-on Rust course by Mainmatter. It teaches Rust fundamentals and the standard library through roughly 100 small exercises, each checked by tests.

## Course Index and Progress

- [Course contents and section index](https://rust-exercises.com/100-exercises/) — follow the section order in the website's navigation.
- [Companion exercise repository](https://github.com/mainmatter/100-exercises-to-learn-rust/tree/main/exercises) — local Cargo packages and tests for the exercises.

Use the official `wr` workshop runner to check each exercise and move through the course. Commit your work on the `my-solutions` branch in the companion repository to preserve progress.

- [ ] Start the course
- [ ] Complete the exercises

## Setup

Install the runner, then clone the companion repository into this directory. Run these commands from `resources/100-exercises/`:

```sh
cargo install --locked workshop-runner
git clone https://github.com/mainmatter/100-exercises-to-learn-rust.git course
cd course
git switch -c my-solutions
wr
```

The `course/` clone is its own Git repository, following the course's recommended setup. Commit exercise progress from inside `course/`; the parent `learning-rust` repository ignores that directory.

## Navigation

Read the lessons on the [course website](https://rust-exercises.com/100-exercises/). In the companion clone, exercises are under `course/exercises/`, grouped into sections. Each exercise is an independent Cargo package with instructions in `src/lib.rs` and tests to check your work.
