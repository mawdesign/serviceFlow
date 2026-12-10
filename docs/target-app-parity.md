# serviceFlow vs OpenSong: parity

What serviceFlow does today, measured against OpenSong, for Phases 1 and 2 of the [roadmap](../ROADMAP.md). Open questions are in [TODO.md](../TODO.md).

**Last reviewed:** 2026-12-11

Each row is one of:

- **Not started**
- **Partial**
- **Built**: implemented and covered by automated tests
- **Confirmed**: also checked against OpenSong or on real hardware

## Summary

| Phase | Not started | Partial | Built | Confirmed |
|---|---:|---:|---:|---:|
| 1 | 14 | 2 | 21 | 0 |
| 2 | 4 | 0 | 0 | 0 |

## Phase 1: files and basic functionality

### Files

| Feature | Status | Notes |
|---|---|---|
| Open an OpenSong data root without conversion | Built | |
| Song files round-trip | Built | A normal save still drops some things a file may hold (TODO.md) |
| Set files round-trip | Built | |
| Display and style settings imported, never written back | Built | |
| Tidy library, change plans, conflicts with outside edits | Built | Beyond OpenSong |

### Library and songs

| Feature | Status | Notes |
|---|---|---|
| Categories, search, hymn number `#n` | Built | Search speed not measured |
| Song editor with preview | Built | |
| Presentation order, slide and line breaks, multilanguage | Built | |
| Chords, transposition, capo | Built | |

### Sets and styles

| Feature | Status | Notes |
|---|---|---|
| Build and edit sets | Built | |
| Custom slide items (OpenSong slides) | Built | |
| Image items | Built | |
| Style items, backgrounds, style precedence | Built | |
| Style editor | Built | Not every OpenSong style field; scripture style not editable |

### Presenting

| Feature | Status | Notes |
|---|---|---|
| Output window on a chosen monitor | Built | |
| Presentation mode: start, presentation helper, Escape ends | Not started | ADR-0009. Today one control window does everything |
| Slide, section and item navigation; shortcuts and clicker | Built | |
| Blank, black, logo | Built | |
| White, freeze, hide, alert | Not started | The remote client uses freeze, hide and alert |
| Blanks between items, auto-advance, transitions | Built | |

### Bible passages

| Feature | Status | Notes |
|---|---|---|
| Present scripture items saved in sets | Not started | Kept as placeholders |
| Read OpenSong Bibles (`.xmm`) and add a passage to a set | Not started | |

### External items

| Feature | Status | Notes |
|---|---|---|
| External items preserved in sets | Built | Placeholders |
| Video | Not started | |
| PowerPoint (`.pptx`, `.ppt`): builds, transitions, embedded video | Not started | |
| Find linked files, relink | Not started | |

### Remote control (OpenSong HTTP API)

The test is our copy of OpenSong-Remote, with our CSS, working unchanged in OBS.

| Feature | Status | Notes |
|---|---|---|
| Status and live updates over a websocket | Not started | |
| Slide list, slide content and slide images | Not started | |
| Slide, section and screen actions | Not started | |
| Song, folder and set lists; present a set; insert a song while presenting | Not started | |
| Shared password; server off until enabled | Not started | |

### Platforms and speed

| Feature | Status | Notes |
|---|---|---|
| Craft framework adopted | Not started | ADR-0008 |
| macOS | Built | Not yet tested on real hardware |
| Windows 10 (church PC) and 11 | Partial | CI has never run; no download; no test recorded |
| Linux | Partial | CI has never run; no test recorded |
| Browser build | Built | Beyond OpenSong |
| Speed targets, including drawing the next item ahead | Not started | #27 |

## Phase 2: the OpenSong feel

Not yet inventoried. These rows are headings to be broken down at the start of the phase.

| Feature | Status | Notes |
|---|---|---|
| Set builder layout and menus | Not started | |
| Presentation helper layout | Not started | |
| Keys and mouse habits | Not started | |
| Dialogs and settings | Not started | |

## Samples needed

Copyrighted or confidential samples go in `Tests/private/`, which is never published.

| Sample | For | State |
|---|---|---|
| An OpenSong Bible | Bible passages | Supplied: `Tests/fixtures/opensong/Scriptures/KJV.xmm` |
| Sets with scripture items | Bible passages | Needed (one example set exists outside the repository) |
| Recent PowerPoint decks | PowerPoint | Needed |
| Videos from recent services, and sets that link them | Video | Needed |
| Our OpenSong-Remote folder and CSS overrides | HTTP API | Needed |
| The church computer's make and age | Video speed | Needed (it runs Windows 10) |
| Whether media files are kept inside the data root | Finding linked files | Needed |
