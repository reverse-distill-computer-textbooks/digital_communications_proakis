# Digital Communications study guide

An independent study companion to John G. Proakis and Masoud Salehi. See the [chapter index](CHAPTERS.md) and [runnable examples](examples.md).

## Edition scope

This guide follows the McGraw-Hill fifth edition (©2008; ISBN 9780072957167) by Proakis and Salehi. The complete first-edition section structure (1983, ISBN 9780070509276) could not be verified. The fifth edition is a labeled alternative, not a reconstruction of the first. This is also distinct from Proakis and Manolakis's *Digital Signal Processing*. See [references](REFERENCES.md).

## How to study

Write the assumed receiver observation before choosing an algorithm. Draw the signal-space axes and noise covariance, then decide what changes if you add channel memory, estimation error, or competing signals. Keep power, symbol energy and bit energy distinct. Decide whether a result is about one code or constellation, an ensemble, or a fundamental limit.

## ISI lab

A synthetic two-tap channel makes one observed sample depend on two transmitted symbols. A trellis keeps the best path conditional on the previous symbol; an exhaustive oracle checks the minimum squared error and deterministic tie rule on short inputs. No live signals or devices are involved.

![Two-tap observation model](diagrams/isi.svg)

[Run the lab](examples/README.md).

## Local reader

From the repository root, run `python3 -m http.server 8000` and open `http://localhost:8000`. The reader fetches the Markdown over HTTP and loads external rendering scripts; Markdown can also be read directly.

Original notes, diagrams and examples. Not affiliated with the publisher or authors. See [LICENSE](LICENSE).
