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

## Results

### Summary

The Rust compiler can handle surprisingly large match statements:

- **Up to ~1,000 arms**: Fast enough, compiles in about a second
- **30,000 arms**: Takes about a minute to compile
- **Beyond 30,000 arms**: RAM becomes a limiting factor; compute isn't pretty either

### Benchmark Data

| N (arms)  | M (memory) | Generate (s) | Compile (s) | Run (s) |
|-----------|------------|--------------|-------------|---------|
| 10        | 1000       | 0.05         |     0.08    | 0.006   |
| 30        | 1000       | 0.05         |     0.11    | 0.003   |
| 100       | 1000       | 0.05         |     0.15    | 0.004   |
| 300       | 1000       | 0.06         |     0.28    | 0.004   |
| 1,000     | 1000       | 0.07         |     0.90    | 0.004   |
| 3,000     | 1000       | 0.12         |     3.14    | 0.005   |
| 10,000    | 1000       | 0.28         |    13.07    | 0.005   |
| 30,000    | 1000       | 0.75         |    60.69    | 0.008   |
| 100,000   | 1000       | 2.41         | 1,560       | 0.168   |

*Raw data available in [`results.csv`](results.csv)*

### Observations

- Code generation and runtime are just fine for this exercise
    - generation is linear with number of arms once the number of arms is non-trivial
    - runtime is essentially constant since we capped to 1000 iterations
- Compile time scales slowly with the number of arms up to a few thousand arms
- It blows up to about a minute with 30,000 arms
- Memory usage is the primary bottleneck beyond that point
    - compilation consumed ~94 GB peak RAM and triggered 4.2+ million page faults on a system with 54 GB total system RAM available
- Eventually memory pressure decreased (resident usage dropped to ~7.5 GB; new page faults stopped), but the compiler kept chugging for a while
- 100,000 arms took 26 minutes to compile. Unclear how much was due to swap thrashing vs just a loooooot of computation