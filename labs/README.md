# Python and Rust labs

All 12 chapters have a runnable demo in both languages. Use Python 3.10+ and Rust 1.85+ from the repository root. Pass chapter numbers for a subset, or omit them to run all 12 experiments.

```bash
python3 labs/modern.py
cargo run --quiet --locked --manifest-path labs/rust/Cargo.toml
python3 labs/modern.py 9 11
cargo run --quiet --locked --manifest-path labs/rust/Cargo.toml -- 9 11
python3 -m unittest discover -s tests -v
cargo test --locked --manifest-path labs/rust/Cargo.toml
python3 labs/check_parity.py
```

| Chapters | Exercises |
| --- | --- |
| 1–4 | Work and span; array addresses; dependency scheduling; precomputed squares |
| 5–8 | Amdahl bound; Newton root; modular exponent; spatial locality |
| 9–12 | Conflict misses; lane reduction with a tail; wrapping inclusive scan; lower bound |

## Native scan case study

The paired examples are portable lane models. The Rust lab also has an optional native AVX2 scan on x86-64. It checks CPU/OS support before dispatch; unsupported hosts print a skip and return exit code 77. The 256-bit shifts scan each 128-bit half locally; a permutation sends the lower half's total to the upper half, and the preceding vector's final prefix is added to all eight lanes. An ordinary scalar loop handles the final 0–7 elements. The tests compare both the portable and (if available) native paths against a scalar oracle with wraparound, unaligned input and short tails.

```bash
cargo run --quiet --release --locked --manifest-path labs/rust/Cargo.toml -- --avx2
```

No timing or speedup is claimed. The critical-path model ignores instruction issue bandwidth; cache labs count modeled line fills without latency overlap or writeback. Rust address and square examples require representable inputs. The modular exponent exercise is for arithmetic study, not constant-time cryptography.

[Python source](./modern.py) · [Rust source](./rust/src/lib.rs)
