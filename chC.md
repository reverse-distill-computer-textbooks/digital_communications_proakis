# Appendix C. Phase errors after adaptation

## C.1. A noisy complex observation

Represent the adaptive receiver output as a complex gain times a selected phase plus complex noise. Fix the symbol and condition on the gain before moving to polar coordinates. The angle relative to the intended symbol, rather than the raw receiver phase, controls the decision error.

## C.2. Angular density and circular moments

To integrate the joint in-phase and quadrature density over radius r, include the polar Jacobian r. The integer Fourier moments E[exp(imθ)] describe the resulting angular law; ordinary linear moments can be misleading near the phase wrap.

## C.3. Slow Rayleigh gain

Condition angle error on the observed gain and integrate over the Rayleigh envelope for a mean. A coherent high-gain formula need not describe deep fades.

## C.4. Fixed gain versus a dominant component

A deterministic gain yields a fixed conditional phase concentration, whereas Rice fading yields a mixture over instantaneous envelopes. To compare, keep mean received power and receiver assumptions explicit.

