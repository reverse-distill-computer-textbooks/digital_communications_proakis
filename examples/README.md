# Offline two-tap ISI detector

Run from the repository root:

```sh
python3 examples/isi.py
rustc --edition=2021 -D warnings examples/isi.rs -o /tmp/isi-guide
/tmp/isi-guide
```

The toy model predicts sample k by a*x[k] + b*x[k−1], with x[k] in {−1,+1}, x[−1]=0, and no forced end state. The detector minimizes the sum of squared residuals against integer-valued observations. With independent equal-variance Gaussian noise, the same squared-distance metric is the maximum-likelihood objective. Ties choose the lexicographically smallest symbol sequence; exact integer arithmetic here makes ties reproducible.

The test compares both cost and path with exhaustive enumeration on 19,525 cases. With taps [1,2] and observed samples [1,1,−1], the path [1,−1,1] has zero cost while independent sign decisions give the wrong path. This is a finite scoring lab, not a timing, noise or RF simulation.
