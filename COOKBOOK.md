# framex cookbook

Run the recipe from a checkout of this crate. The Rust source shows the
inputs, calculation, and numerical checks.

## Cantilever displacement and root moment

### Problem

Find the tip deflection and support moment of a loaded cantilever.

### Run

```sh
cargo run --locked --example cantilever
```

[Runnable Rust source](examples/cantilever.rs)

### Inputs and units

Use a 3 m beam with area 0.01 m², second moment of area 8e-6 m⁴, and
Young's modulus 200 GPa. Apply a downward 2,000 N point load.

### Expected results

The tip moves 11.25 mm down and the base moment is 6,000 N·m
counterclockwise. The example checks both values.

### How it works

Fix the base, apply the load at the tip, and call `evaluate()`.
Compare the signed displacement with `-P L³ / (3 E I)` and the
support moment with `P L`.

### Combine with EngX

Read section properties from [structural-shapes](https://github.com/cmccomb/structural-shapes)
and pass beam reactions to [trussx](https://github.com/cmccomb/trussx) in the
[linkage-loaded deck](https://github.com/cmccomb/engx/blob/main/examples/linkage_loaded_deck.md).
