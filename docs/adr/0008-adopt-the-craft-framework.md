# Follow ArtCraft: adopt the Craft framework

Supersedes ADR-0006.

serviceFlow has one AI-assisted contributor; the ArtCraft projects have many. We therefore follow ArtCraft's design patterns and keep up with their changes, rather than keeping our own variants of what they already maintain. `craft-libs` is now a framework with a runtime that applications install, and we adopt it, runtime included.

An exception to an ArtCraft pattern is allowed only where file compatibility, OpenSong habits or a live service require it (ADR-0010), and each exception is written down in an ADR.

Staying on selected `craft-libs` crates as plain libraries was recommended in `docs/research/artcraft-refactor-impact.md` and rejected: it would drift further from upstream with every release. Its main objection, that the runtime takes over Escape and unfocused arrow keys, weakens once OpenSong's behaviour is the target (ADR-0009).

## Consequences

- The move starts with a time-boxed spike showing that clicker keys, Escape and the live control keys work under the runtime. If it fails, we stay on selected crates and revisit this decision.
- It happens before testing on real hardware, so that testing is done once, on the stack we ship.
- Still true from ADR-0006: the crates are git dependencies pinned to one revision, with the matching egui and winit forks; the two forks move together. A move of the pin is deliberate.
