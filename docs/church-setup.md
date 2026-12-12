# Church setup (the reference installation)

This is how the church that drives serviceFlow's requirements runs a service today, with OpenSong. Some items are due for a refresh. Phase 1 is done when this setup could run a real service with serviceFlow in place of OpenSong. No confidential material belongs in this file.

```mermaid
flowchart LR
    subgraph PC["Windows PC - Windows 10"]
        direction TB
        OpenSong["OpenSong"]
        Office["MS Office 2016 (PowerPoint)"]
        VLC["VLC"]
        NDISC["NDI Screen Capture"]
    end
    PCMon["PC Monitor (Display 1)"]
    Proj["Projector (Display 2, extended)"]
    subgraph MAC["Mac mini - macOS Tahoe"]
        direction TB
        OBS["OBS Studio"]
        Zoom["Zoom"]
    end
    MacMon["Mac Monitor"]
    Cam["PTZ Camera"]
    Mixer["Audio Mixer"]
    Net{{"Church network (NDI)"}}
    Meeting(["Zoom meeting, remote attendees"])

    PC --> PCMon
    PC --> Proj
    MAC --> MacMon
    NDISC -. "PC screen via NDI" .-> Net
    Cam -. "Video via NDI" .-> Net
    Net -. "NDI sources" .-> OBS
    Mixer -- "USB audio" --> OBS
    OBS -- "Virtual camera + audio" --> Zoom
    Zoom -- "Video + audio out (one-way)" --> Meeting
```

## What this means for serviceFlow

| Fact | Implication |
|---|---|
| OpenSong, PowerPoint 2016 and VLC all run on the one Windows 10 PC | serviceFlow replaces all three there (ADR-0011), so video and PowerPoint playback must be fast on that PC's hardware. |
| Projector is an extended display (Display 2) | Presentation mode must open full screen on a chosen display and leave the operator's display free for the presentation helper. |
| NDI Screen Capture sends the PC's screen to OBS | The capture must see the presentation output, including native video. Test this early: some capture methods miss hardware-decoded video. Native NDI output is Phase 3. |
| OBS runs on a separate Mac mini and overlays text on the camera | The HTTP API and websocket must be reachable across the church network (firewall rule on Windows), and the OpenSong-Remote client must work against it unchanged. |
| The PC's audio travels with its NDI feed, and the mixer feeds OBS by USB | serviceFlow video audio must play on the PC's default output so NDI Screen Capture picks it up. |
| Zoom audio is one-way | Nothing from the meeting returns to the room, so serviceFlow needs no audio routing for it. |

## Answers so far

- NDI Screen Capture captures the projector display only. Nothing on the operator's monitor reaches Zoom.
- The PC's audio goes to the mixer via NDI, alongside the video.
- VLC video is captured by NDI Screen Capture today, so serviceFlow's native video must be captured the same way (to be tested).
- The PC is probably an HP EliteDesk Mini, possibly a G2 (about 2016-2017). Exact model still to be confirmed.

## Open questions

- Exact model and specification of the PC (processor and graphics), for the video speed test in ROADMAP step 1.
