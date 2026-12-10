# Presenting is a mode, started and ended as in OpenSong

The operator prepares in the set builder, starts a presentation, runs it from the presentation helper, and ends it with Escape, at once and without confirmation. Clicker and arrow keys act only while the presentation or the helper has focus.

The first Phase 1 spec said the opposite ("Escape never clears the output") to guard against accidents. Operators' habits from OpenSong outweigh that guard (ADR-0010).

## Consequences

- The presentation helper offers no editing in Phases 1 and 2, as in OpenSong. Inserting a song from a remote client is the one change allowed while presenting; the inserted song lasts for that presentation and is not saved to the set.
- Editing during a presentation is a Phase 3 feature, so nothing in the engine should assume the set and songs are frozen while presenting.
