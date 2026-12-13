<h1 align="center">Ardour - Multitrack Recording and Mixing DAW for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ffa500?style=flat" alt="Version 2026"></p>

<p align="center"><i>Ardour - digital audio workstation, multitrack recording, non-destructive editing, plugin hosting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ardour on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup and Launch</h2>

<p align="center">
  <a href="https://bilal-studio-2001.github.io/ardour/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Ardour

Ardour is a multitrack digital audio workstation from the Ardour project, distributed for Windows by the Ardour community. It records, edits, and mixes audio with a non-destructive workflow and supports VST and LV2 plugins for processing.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Audio device | Any Windows audio device | ASIO-capable audio interface |
| Storage | 500 MB free | SSD with 20 GB free for session audio |
| Session format | Ardour session folder (.ardour) | Same, on a dedicated audio drive |

## Recipes

### Recipe 1: Record a multitrack take from an audio interface

Capture several inputs at once into a new session.

1. Open Ardour and choose Session > New, then set the sample rate and folder.
2. In the Audio/MIDI Setup dialog, select your ASIO device and confirm the input count.
3. Add tracks via Track > Add Track, choosing Audio and the number of channels you need.
4. Arm each track, press the master record button, then click Play to roll.
5. Press Stop, then Session > Save to keep the take.

**Gotcha:** If inputs are silent, check the Audio Connections window and confirm each track's input is mapped to the right hardware channel.

### Recipe 2: Punch in over a mistake without losing the surrounding audio

Replace a short bad section while keeping the rest of the take intact.
​
1. Select the range tool and drag over the section you want to replace.
2. Enable punch recording in the toolbar and set the punch in and out points to your selection.
3. Arm the track and start playback a few seconds before the punch point.
4. Play the part; recording engages only inside the punch range.

**Gotcha:** Punch mode records a new region on the same track, so enable layered or stacked region mode if you want to compare versions afterward.

### Recipe 3: Comp a vocal from multiple takes

Build one finished vocal line from several recorded passes.

1. Record each take onto its own track, or enable layered recording on one track.
2. Stack the takes and switch to the range tool.
3. Drag small ranges from different layers into a new comp track or use the layer selection shortcut.
4. Crossfade the seams by hovering at each boundary and dragging the fade handle.
​
**Gotcha:** Crossfades are short by default; zoom in before dragging fade handles or you may leave audible clicks at the joins.

### Recipe 4: Load a VST plugin and automate a parameter

Add an effect and draw automation so it changes over time.

1. Right-click a track's processor box and choose New Plugin, then pick a VST or LV2 plugin.
2. Open the plugin's generic controls and right-click the parameter you want to automate.
3. Choose Edit > Automation > Show Automation Lane for that parameter.
4. Switch to Draw mode and draw the curve across the timeline.

**Gotcha:** Automation is written in the current automation mode; if the track is in Manual, your drawn curve will be ignored until you switch to Touch, Write, or Play.

### Recipe 5: Export a finished mix to a stereo WAV

Render the session to a deliverable file.
​
1. Set the master fader to a sensible level and check for clipping with the meters.
2. Choose Session > Export > Export to Audio File.
3. Pick a preset (CD quality or a custom format), set the file name and output folder.
4. Click Export and wait for the progress dialog to finish.

**Gotcha:** Export uses the master bus by default; if your mix routes elsewhere, add that bus as an export channel in the export dialog first.

### Recipe 6: Set up a tempo map and a click for a new song

Give the session a grid so MIDI and audio stay aligned.

1. Open Window > Tempo and meter and set the project tempo and time signature.
2. Enable the metronome in the toolbar and set its level in the same dialog.
3. If the song changes tempo, add tempo markers by right-clicking the ruler and choosing Add Tempo.
4. Record or drag audio to the grid and use Edit > Snap to keep things aligned.

**Gotcha:** Changing the project tempo after audio is recorded does not time-stretch existing regions unless you enable stretch mode on those regions first.

## FAQ

### Can Ardour open sessions created on macOS or Linux?

Yes. Ardour session folders are portable across platforms, so copy the entire session directory, including the interchange and peaks subfolders, to keep media links intact.

### Does Ardour for Windows support ASIO drivers?

Yes, Ardour exposes ASIO devices through the Audio/MIDI Setup dialog, and ASIO is the recommended backend for low-latency recording on Windows.

### Where are plugin and session settings stored?

Plugin scans, recent sessions, and preferences live under your user profile in the Ardour configuration folder; back it up if you want to move your setup to another machine.

### Can I run Ardour alongside another DAW or app using the same interface?

Only if the other app releases the ASIO device. Windows ASIO drivers are typically exclusive, so close other audio software before starting Ardour.

## Notes

Ardour is developed by the Ardour project and is distributed under the GNU General Public License. Windows builds are provided by the Ardour community. VST is a trademark of Steinberg Media Technologies GmbH. Windows is a trademark of Microsoft Corporation.

<!-- m:ead3d45977 -->

