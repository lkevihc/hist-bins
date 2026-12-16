# hist-bins

A small study of fixed-width integer histograms. Input is read as whitespace or
comma separated integers, one record per token; blank lines and lines beginning
with `#` are skipped. Bin width is derived from the observed range unless
`--width` overrides it, and the last bin is closed on the right.

```
cargo run --quiet -- nums.txt --bins 10
```

```
[       0,       10) 4 ####
[      10,       20) 7 #######
```

Use `--width N` to fix the bin size yourself. Run the tests with `cargo test`.
