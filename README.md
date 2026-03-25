## Problem statement

I ran across a reddit post which asks whether the Rust compiler can hanlde "gigantic match statements".

### The original post:

 I'm making a hobbyist programming language. Currently it uses a bytecode interpreter, but I want to translate the bytecode to C or Rust.

There're no functions in my bytecode. There are only jumps and stack push/pops. My language heavily uses tail calls (it's necessary because it's purely functional) and I put a lot of effort in the bytecode optimization.

So, if I translate the bytecode to C, there would be a gigantic main function with a lot of goto labels. If I choose Rust, I'll use a single gigantic match statement to simulate jumps (I can't think of better solution). There will be at least thousands of match arms and some times hundreds of thousands of arms.

I haven't written such ridiculous rust code by hand. Can the rust compiler handle such thing? Has anyone tried similar approach?

EDIT: fix typo

source: https://www.reddit.com/r/rust/comments/1s25hnn/can_rust_compiler_handle_gigantic_match_statements/

### Additional context:


Q: Why do you need thousands of match arms? What does this bytecode instruction set look like?

A: There are 20~30 instructions in my bytecode. What I meant was there will be one match arm per jump instruction. It would be like:

```
match program_counter {
    0 => {
        // do something

        // this is equivalent to jump instruction
        program_counter = 30;
    },
    1=> {
        // do something
    },
    // ...
}
```

Each match arm is like basic block of LLVM, or rust MIR.

source: https://www.reddit.com/r/rust/comments/1s25hnn/comment/oc5udqi/

## What I want to do

Let's just try it! How about a script which takes an input N and creates a match statement with N arms. Then we can try to compile it and see how it goes.

Here's what I am thinking the arms 1 to N can do:

Some of them print a short message, like "Arm 1", "Arm 2", etc, then jump to a static arm.
Some do some arithmetic on the program_counter, taking care to not overflow or underflow.
Some halt the program.

Let's also give the program a bit of state to work with. Have the script also take a parameter M for the size of the memory.
Then, some of the arms will ask the user for two inputs, the index and the new value, and update the memory at that index.
Or, just ask an index, and output current value.
Or, do some arithmetic with values in memory.
Or, print the whole memory.
Or, update the program counter based on the memory contents.

When the script runs to generate the match statement, lets have it's choices of arms be pseudo-random, but seeded so it's reproducible.

So the input to the program will be
   generate-match-statement <N> [<M> [<seed>]]

where M defaults to 10 and seed defaults to 42.
