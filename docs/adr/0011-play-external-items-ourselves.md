# External items are shown by serviceFlow, not by other programs

OpenSong shows an external item by launching PowerPoint or VLC. Escaping that hand-off was a main reason for building serviceFlow, so Phase 1 draws PowerPoint presentations and plays video itself. The set file keeps OpenSong's external item as a link to the file: we ignore which application it names, so OpenSong can still open the same set. Anything serviceFlow alone needs goes in the sidecar (ADR-0003).

- A link is tried as stored, then by filename inside the data root, then the operator is asked to relink. The set file changes only on a relink.
- Items that launch an arbitrary program stay placeholders.
- There is no "open in PowerPoint" fallback. Operators check slides in the set builder beforehand.
- PowerPoint: `.pptx` and `.ppt`, with click-by-click builds, transitions and embedded video. We depend on DeckCraft's presentation crates at a pinned revision, because copying a renderer we would then maintain alone is what ADR-0008 avoids. A spike first confirms they can be used outside DeckCraft; we move to a shared `craft-libs` presenter when one exists. This is an exception to ADR-0005 for PowerPoint slides only.
- Video: the `craft-libs` pure-Rust decoders. Their speed on the church computer is measured early, because a bad result would change this plan.
