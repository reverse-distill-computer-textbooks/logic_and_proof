# Logic and Proof: study companion

Original notes for the [community Lean 4 revision of *Logic and Proof*](https://leanprover-community.github.io/logic_and_proof/) by Jeremy Avigad, Joseph Hua, Robert Y. Lewis, and Floris van Doorn. The guide follows its 23 chapters and natural-deduction appendix. Examples and practice problems here are new; use the book for its exercises and fuller proofs.

The reader tracks the community site's heading order and [source revision ce02070](https://github.com/leanprover-community/logic_and_proof/tree/ce02070c7de23777681cba0926aaf52473bff867), not the older [Lean 3 text](https://leanprover.github.io/logic_and_proof_lean3/). The community website's title contains “3.18.4” and the source retains a Lean 3 package file; neither is the toolchain used in this companion. The original lab below was checked with Lean **4.34.0** and needs no Mathlib. This checks the companion lab, not the upstream book's build.

## Read

Run `python3 -m http.server 8000 --bind 127.0.0.1` here, then open [localhost:8000](http://127.0.0.1:8000/). The reader loads Markdown on demand and uses pinned CDN dependencies. Or open [Start here](chapters/start.md) directly on GitHub.

## Run the lab

Install Lean 4.34.0 (the [Lean installer](https://lean-lang.org/install/) manages versions), Python 3 and stable Rust. With Elan installed, the included `lean-toolchain` selects the verified Lean release.

```sh
lean labs/ChannelWitness.lean
python3 -m unittest discover -s labs -p 'channel_witness.py'
python3 labs/channel_witness.py
rustc --edition=2021 --test labs/channel_witness.rs -o /tmp/channel-test
/tmp/channel-test
rustc --edition=2021 labs/channel_witness.rs -o /tmp/channel-demo
/tmp/channel-demo
```

The Lean file proves that one shared witness implies per-device witnesses and refutes the converse. Python and Rust compare two exhaustive finite searches with a separate bit-mask oracle on all 64 small models. They both report `[(3, 6), (3, 9)]`; these are the two masks for which each active device has a compatible channel but there is no common channel. The finite tests illustrate the proof rather than verifying the general implication.

The repository license covers these original materials, not the upstream textbook.
