# Appendix A. Matrix tools for receivers

## A.1. Eigen-directions

A Hermitian covariance has an orthonormal eigenbasis with nonnegative eigenvalues. Eigenvalues near zero identify directions with little observed variation.

## A.2. Left and right singular vectors

For rectangular H, the SVD connects input and output coordinates with nonnegative gains. Check reconstruction and reconstruction under dropping a weak mode.

## A.3. Norm and sensitivity

The 2-norm equals the largest singular value; for an invertible square matrix the ratio of largest to smallest measures worst-case relative sensitivity. Check definitions before comparing rectangular or rank-deficient cases.

## A.4. A generalized inverse

The Moore–Penrose inverse reciprocates nonzero singular values and maps the other directions to zero. Tiny nonzero values amplify perturbations, motivating a threshold.
