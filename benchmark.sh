#!/bin/bash

# Benchmark script for gigantic match statement generator
# Iterates through increasing N values and measures performance

set -e

N_VALUES=(10 30 100 300 1000 3000 10000 30000 100000)
M=1000
SEED=42
INPUT_FILE="input.txt"
RESULTS_FILE="results.csv"

# Ensure results file has header if it doesn't exist or is empty
if [ ! -s "$RESULTS_FILE" ]; then
    echo "N,M,seed,generate_time,compile_time,run_time" > "$RESULTS_FILE"
fi

# Build the generator first
echo "Building generator..."
cargo build --quiet --bin generate-match-statement --release

echo "Starting benchmark runs..."

for N in "${N_VALUES[@]}"; do
    echo ""
    echo "========== N=$N, M=$M =========="
    
    OUTPUT_FILE="generated_${N}.rs"
    
    # Measure generation time
    echo "Generating program with N=$N arms..."
    START_GEN=$(date +%s.%N)
    cargo run --quiet --bin generate-match-statement --release -- "$N" "$M" "$SEED" > "$OUTPUT_FILE" 2>&1
    END_GEN=$(date +%s.%N)
    GEN_TIME=$(echo "$END_GEN - $START_GEN" | bc)
    echo "  Generate time: ${GEN_TIME}s"
    
    # Measure compilation time
    echo "Compiling generated program..."
    START_COMP=$(date +%s.%N)
    if rustc --edition 2024 "$OUTPUT_FILE" -o "generated_${N}" 2>/dev/null; then
        END_COMP=$(date +%s.%N)
        COMP_TIME=$(echo "$END_COMP - $START_COMP" | bc)
        echo "  Compile time: ${COMP_TIME}s"
        
        # Measure runtime (with timeout to avoid hanging)
        echo "Running program..."
        START_RUN=$(date +%s.%N)
        timeout 30 ./"generated_${N}" < "$INPUT_FILE" > /dev/null 2>&1 || true
        END_RUN=$(date +%s.%N)
        RUN_TIME=$(echo "$END_RUN - $START_RUN" | bc)
        echo "  Run time: ${RUN_TIME}s"
        
        # Append results
        echo "$N,$M,$SEED,$GEN_TIME,$COMP_TIME,$RUN_TIME" >> "$RESULTS_FILE"
        
        # Clean up binary
        rm -f "generated_${N}"
    else
        echo "  Compilation failed!"
        echo "$N,$M,$SEED,$GEN_TIME,FAILED,FAILED" >> "$RESULTS_FILE"
    fi
    
    # Clean up source
    rm -f "$OUTPUT_FILE"
done

echo ""
echo "Benchmark complete! Results in $RESULTS_FILE"
