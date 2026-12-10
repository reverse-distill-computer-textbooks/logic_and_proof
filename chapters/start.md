# Start here

This companion follows the [community Lean 4 revision of *Logic and Proof*](https://leanprover-community.github.io/logic_and_proof/). Read the book for the formal presentation; use these notes to practice deciding which proof move is valid and why.

## Where to begin

- If you think in code, start with [propositions and proofs](04.md), then try the [quantifier lab](09.md).
- If your proof feels plausible but won't go through, try the [semantic view](06.md) or build a [first-order countermodel](10.md).
- If you only need a reminder of which assumptions are in scope, use the [natural-deduction appendix](24.md).

## Lab: one witness or many?

![The compatibility matrix has two yes entries on its diagonal. Each row contains a yes, but no column contains a yes in both rows.](../assets/channel-matrix.svg)

- [Lean theorems](../labs/ChannelWitness.lean)
- [Python finite model](../labs/channel_witness.py)
- [Rust finite model](../labs/channel_witness.rs)

### Read the proof as a typed function

A controller needs one channel that every active device can use. This is a compatibility question, not a claim about contention, bandwidth, or actual scheduling.

| Lean statement | Familiar reading |
| --- | --- |
| `∃ c, ∀ d, active d → works d c` | Find one channel, then check every active device against it. |
| `∀ d, active d → ∃ c, works d c` | For each active device, find a channel for that device. |

Think of the first proof as a pair: a channel and a function that accepts a device plus evidence it is active, then returns evidence that the channel works. The theorem turns that shared pair into a per-device function:

```text
function localWitness(shared):
    (channel, guarantee) = shared
    return function(device, activeEvidence):
        return (channel, guarantee(device, activeEvidence))
```

This is typed pseudocode. Ordinary Python does not certify that a Boolean value is evidence about that precise device and channel. Lean's types do.

To see why the converse fails, give device 0 only channel 0 and device 1 only channel 1. The local loop finds two witnesses; the shared loop fails to find one common witness. In Python this is the difference between `all(any(...))` and `any(all(...))` with the devices outermost in the first expression and channels outermost in the second. If no devices are active, either fixed channel works vacuously. If there are no channels either, the local requirement still holds and the shared one does not.


## A quick study routine

Translate the claim into “given” and “return” before trying tactics. With quantifiers, circle what gets picked first. Then try to break the claim on two or three objects. A countermodel can tell you to stop chasing a proof; a successful finite test still doesn't give a proof in general.
