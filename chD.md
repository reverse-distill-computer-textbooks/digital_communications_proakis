# Appendix D. Covariance square roots


For a Hermitian positive-definite covariance C, Cholesky gives C=LLᴴ with triangular L. Multiplying a white unit-covariance noise vector by L generates the desired covariance; applying a triangular solve with L whitens it. A singular covariance may need a rank-aware eigendecomposition instead. Check residual reconstruction before interpreting the resulting noise samples.
