use std::env;

const SEED_DEFAULT: u64 = 42;
const MEMORY_SIZE_DEFAULT: usize = 10;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <N> [<M> [<seed>]]", args[0]);
        eprintln!("  N: number of match arms");
        eprintln!("  M: memory size (default: {})", MEMORY_SIZE_DEFAULT);
        eprintln!("  seed: random seed (default: {})", SEED_DEFAULT);
        std::process::exit(1);
    }

    let n: usize = args[1].parse().expect("N must be a positive integer");
    let memory_size: usize = args
        .get(2)
        .map(|s| s.parse().expect("M must be a positive integer"))
        .unwrap_or(MEMORY_SIZE_DEFAULT);
    let seed: u64 = args
        .get(3)
        .map(|s| s.parse().expect("seed must be a positive integer"))
        .unwrap_or(SEED_DEFAULT);

    let mut rng = LcgRng::new(seed);

    println!("use std::io::{{self, Write}};");
    println!();
    println!("fn main() {{");
    println!("    let mut program_counter: usize = 0;");
    println!("    let mut memory: [i64; {}] = [0; {}];", memory_size, memory_size);
    println!("    let mut halted = false;");
    println!("    let mut iterations: usize = 0;");
    println!();
    println!("    while !halted && iterations < 1000 {{");
    println!("        iterations += 1;");
    println!("        match program_counter {{");

    for i in 0..n {
        generate_arm(i, n, memory_size, &mut rng);
    }

    println!("            _ => {{");
    println!("                println!(\"Invalid program counter: {{}}\", program_counter);");
    println!("                halted = true;");
    println!("            }}");
    println!("        }}");
    println!("    }}");
    println!("    if iterations >= 1000 {{");
    println!("        println!(\"Stopped after 1000 iterations\");");
    println!("    }} else {{");
    println!("        println!(\"Program halted after {{}} iterations\", iterations);");
    println!("    }}");
    println!("}}");
}

fn generate_arm(arm_idx: usize, total_arms: usize, memory_size: usize, rng: &mut LcgRng) {
    let arm_type = rng.next_u32() % 100;

    println!("            {} => {{", arm_idx);

    if arm_type < 15 {
        let target = rng.next_u32() as usize % total_arms;
        println!("                println!(\"Arm {}: jumping to {}\");", arm_idx, target);
        println!("                program_counter = {};", target);
    } else if arm_type < 30 {
        let offset = (rng.next_u32() % 10) as i32 - 5;
        let wrapped_target = ((arm_idx as i32 + offset).rem_euclid(total_arms as i32)) as usize;
        println!("                println!(\"Arm {}: offset {} -> wrapping to {}\");", arm_idx, offset, wrapped_target);
        println!("                program_counter = {};", wrapped_target);
    } else if arm_type < 40 {
        println!("                println!(\"Arm {}: halting\");", arm_idx);
        println!("                halted = true;");
    } else if arm_type < 55 {
        println!("                print!(\"Arm {}: enter memory index: \");", arm_idx);
        println!("                std::io::stdout().flush().unwrap();");
        println!("                let mut input = String::new();");
        println!("                std::io::stdin().read_line(&mut input).unwrap();");
        println!("                let idx: usize = input.trim().parse().unwrap_or(0) % {};", memory_size);
        println!("                print!(\"Arm {}: enter new value: \");", arm_idx);
        println!("                std::io::stdout().flush().unwrap();");
        println!("                let mut input2 = String::new();");
        println!("                std::io::stdin().read_line(&mut input2).unwrap();");
        println!("                let val: i64 = input2.trim().parse().unwrap_or(0);");
        println!("                memory[idx] = val;");
        println!("                println!(\"Set memory[{{}}] = {{}}\", idx, val);");
        let next = rng.next_u32() as usize % total_arms;
        println!("                program_counter = {};", next);
    } else if arm_type < 70 {
        println!("                print!(\"Arm {}: enter memory index to read: \");", arm_idx);
        println!("                io::stdout().flush().unwrap();");
        println!("                let mut input = String::new();");
        println!("                io::stdin().read_line(&mut input).unwrap();");
        println!("                let idx: usize = input.trim().parse().unwrap_or(0) % {};", memory_size);
        println!("                println!(\"memory[{{}}] = {{}}\", idx, memory[idx]);");
        let next = rng.next_u32() as usize % total_arms;
        println!("                program_counter = {};", next);
    } else if arm_type < 80 {
        let idx1 = rng.next_u32() as usize % memory_size;
        let idx2 = rng.next_u32() as usize % memory_size;
        let idx3 = rng.next_u32() as usize % memory_size;
        let ops = ["+", "-", "*", "max", "min"];
        let op = ops[rng.next_u32() as usize % ops.len()];
        if op == "+" {
            println!("                memory[{}] = memory[{}] + memory[{}];", idx3, idx1, idx2);
        } else if op == "-" {
            println!("                memory[{}] = memory[{}] - memory[{}];", idx3, idx1, idx2);
        } else if op == "*" {
            println!("                memory[{}] = memory[{}] * memory[{}];", idx3, idx1, idx2);
        } else if op == "max" {
            println!("                memory[{}] = if memory[{}] > memory[{}] {{ memory[{}] }} else {{ memory[{}] }};", idx3, idx1, idx2, idx1, idx2);
        } else {
            println!("                memory[{}] = if memory[{}] < memory[{}] {{ memory[{}] }} else {{ memory[{}] }};", idx3, idx1, idx2, idx1, idx2);
        }
        println!("                println!(\"Arm {}: memory[{}] = memory[{}] {} memory[{}] = {{}}\", memory[{}]);", arm_idx, idx3, idx1, op, idx2, idx3);
        let next = rng.next_u32() as usize % total_arms;
        println!("                program_counter = {};", next);
    } else if arm_type < 90 {
        println!("                println!(\"Arm {}: memory = {{:?}}\", memory);", arm_idx);
        let next = rng.next_u32() as usize % total_arms;
        println!("                program_counter = {};", next);
    } else {
        let idx = rng.next_u32() as usize % memory_size;
        println!("                let target = (memory[{}] as usize) % {};", idx, total_arms);
        println!("                println!(\"Arm {}: jumping based on memory[{}]={{}} -> {{}}\", memory[{}], target);", arm_idx, idx, idx);
        println!("                program_counter = target;");
    }

    println!("            }}");
}

struct LcgRng {
    state: u64,
}

impl LcgRng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((self.state >> 32) & 0xFFFFFFFF) as u32
    }
}
