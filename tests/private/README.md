# Private test material

Everything in this folder except this file is ignored by git, because this repository is public. Put copyrighted or confidential material here: real sets, songs, PowerPoint decks, videos and so on.

- Never copy anything from here into a committed file, including test snapshots, issue text and bug reports.
- Tests that use it must skip when it is absent, since CI and other checkouts (git worktrees among them) do not have it.
- Git does not back it up. Keep your own copy.

Suggested layout: a data root in OpenSong layout (`opensong/Songs`, `opensong/Sets`, ...), with `media/` and `remote/` (OpenSong-Remote and its CSS) beside it.

The real songs *How Deep the Father's Love* and *A Gift* are in `opensong/Songs/` here. The committed fixtures with the same file names are stand-ins with invented lyrics and the same structure, so CI still runs.
