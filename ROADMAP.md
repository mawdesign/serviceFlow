# serviceFlow roadmap

serviceFlow is a successor to OpenSong: first the same files and functions, faster and more capable; then the same feel; then new things. Progress on Phases 1 and 2 is recorded in [docs/target-app-parity.md](docs/target-app-parity.md). Words follow [GLOSSARY.md](GLOSSARY.md), and conflicts between goals are settled by [ADR-0010](docs/adr/0010-order-of-precedence.md).

## Phase 1: file compatibility and basic functionality

**Done when** our church could run a real service on serviceFlow, with OpenSong as the fallback.

Songs and sets round-trip with OpenSong. Presentation mode, Bible passages, an HTTP API that works with our remote client, and PowerPoint and video shown by serviceFlow itself.

Order of the remaining work:

1. Adopt the Craft framework (ADR-0008), then a quick video speed test on the church computer.
2. Presentation mode (ADR-0009) and the HTTP API.
3. Bible passages.
4. Video.
5. PowerPoint (ADR-0011).
6. Testing on real hardware (macOS, Windows 11 and the church's Windows 10 PC) and speed targets.

## Phase 2: the OpenSong feel

**Done when** an operator can switch from OpenSong without training.

The set builder and presentation helper match OpenSong in layout, menus, keys and habits. This phase starts with an inventory of OpenSong's interface.

## Phase 3: new features

Listed so that decisions made now leave room for them. The order is not yet decided.

| Feature | What it means for decisions now |
|---|---|
| **Remote web views** built in, in the manner of [OpenSong-Remote](https://github.com/crbcrb/OpenSong-Remote): control, stage display, pulpit tablet and streaming overlay layouts | The HTTP API and its live updates are the base. Keep "what an output shows" separate from how a view lays it out; allow many outputs and many remote clients. |
| **NDI** output (in recent OpenSong releases; not yet used by us) | The renderer should be able to draw an output that is not a window. |
| **New media in sets**: internet video (such as YouTube) and PDF | A set item's source should not be assumed to be a local file. |
| **Music notation**: LilyPond sheets stored with songs, printable and viewable through the remote service | Song files must stay readable by OpenSong, so notation lives beside them (sidecar or its own file), and renaming a song must carry it along. |
| **Editing during a presentation**: fix a typo, add a presentation or photos from a USB stick without stopping | Never assume the set and songs are frozen while presenting; a change must not move what is live. |
| **Remote storage and sync** | Storage stays behind async traits (ADR-0004). |
| **MCP** | Every change stays a command (ADR-0001). |
