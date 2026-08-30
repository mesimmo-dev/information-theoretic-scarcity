# Information-Theoretic Scarcity

A compact Rust implementation for estimating information scarcity across discrete observation frequencies.

The model derives the probability associated with each observation frequency and calculates its information content in bits using a logarithmic information measure.

Observations are subsequently classified across three scarcity states:

* `abundant`
* `constrained`
* `scarce`

## Structure

```text
information-theoretic-scarcity/
├── README.md
└── main.rs
```

## Implementation

`main.rs` contains the frequency normalization, information-score calculation, scarcity classification, and formatted reporting pipeline.
