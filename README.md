# Factory Machines

## Problem Description

This project solves the CSES **Factory Machines** problem.

A factory contains multiple machines that produce products at different rates. Given the production time of each machine and a target number of products, the objective is to determine the minimum time required to produce at least the target number of products.

This project implements two algorithms and compares their performance using Criterion benchmarks.

---

## Algorithms

### Algorithm 1: Binary Search

This algorithm performs a binary search on the answer (time).

For each candidate time:

* Calculate how many products all machines can produce.
* If enough products are produced, search the lower half.
* Otherwise, search the upper half.

This is the optimal solution for the problem.

**Time Complexity**

* O(n log(max_time))

**Space Complexity**

* O(1)

---

### Algorithm 2: Linear Search (Naive Simulation)

This algorithm starts from time zero and increases the time one second at a time.

For each time value:

* Calculate the total number of products produced by all machines.
* Stop once the required number of products has been reached.

This implementation is included for comparison purposes.

**Time Complexity**

* O(answer × n)

**Space Complexity**

* O(1)

---

## Benchmark Results

Criterion Benchmark

| Algorithm     | Average Time |
| ------------- | -----------: |
| Binary Search |      ~950 ns |
| Linear Search |     ~66.5 µs |

---

## Benchmark Interpretation

Both algorithms correctly compute the minimum production time required to manufacture the target number of products.

The Binary Search algorithm is significantly faster because it searches the answer space logarithmically instead of checking every possible time value.

The benchmark results show:

* Binary Search: approximately **950 ns**
* Linear Search: approximately **66.5 µs**

The Binary Search implementation is roughly 70 times faster than the Linear Search implementation. This improvement comes from reducing the number of candidate time values that must be evaluated while using constant extra memory.

Although both algorithms always return the correct answer, the Binary Search algorithm is the preferred solution for large inputs and satisfies the CSES time limits efficiently.

---

## Project Structure

```text
factory_machines/
│
├── Cargo.toml
├── Cargo.lock
├── README.md
├── benches/
│   └── benchmark.rs
├── src/
│   ├── lib.rs
│   └── main.rs
└── tests/
    └── factory_machines_tests.rs
```

---

## Running the Program

```bash
cargo run
```

Run with redirected input:

```bash
cargo run < input.txt
```

---

## Running Tests

```bash
cargo test
```

---

## Running Benchmarks

```bash
cargo bench
```

---

## Project Features

* Two independent algorithms
* Binary Search implementation
* Linear Search implementation
* Unit tests
* Criterion benchmarks
* Complexity analysis
* Benchmark interpretation
* Modular Rust project structure
* Compatible with the CSES problem requirements

---

## CSES Exercise

Exercise Description:

https://cses.fi/problemset/task/1620
