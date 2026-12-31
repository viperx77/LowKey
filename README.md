# LowKey for Windows x64

LowKey is a local bass practice app built in Rust. Separate bass from a recording, follow synchronized tablature or bass-clef notation, and loop passages at a slower tempo. Saved songs reopen without repeating separation.

[Windows downloads](https://github.com/viperx77/LowKey/releases) · [Practice guide with screenshots](docs/practice-guide.md) · [Build from source](#build-from-source) · [Configuration](#configuration) · [Rocksmith setup](#rocksmith-search)

![LowKey showing synchronized bass clef and tablature with a highlighted practice loop](docs/images/practice.png)

*An A minor scale at 0.75× speed. The shaded measure repeats while the purple highlight follows the current note.*

[Download A Minor Scale.mp3](https://raw.githubusercontent.com/viperx77/LowKey/main/assets/A%20Minor%20Scale.mp3) or open `assets/A Minor Scale.mp3` from your checkout. The 22.5-second exercise starts with four kick beats and runs through the scale twice at 96 BPM.

## Windows downloads and upgrades

**Installer** — Download **LowKey-vX.Y.Z-setup-x64.exe** from [Releases](https://github.com/viperx77/LowKey/releases). Compare its SHA-256 with SHA256SUMS.txt before running. Setup installs for your Windows account in `%LOCALAPPDATA%\Programs\LowKey` by default. It checks the Visual C++ x64 runtime and offers the Microsoft download if required. Run the downloaded runtime installer, then retry setup. The CPU model and DirectML are included. Setup includes the GPU add-on automatically when it finds the NVIDIA driver. CUDA 12 and cuDNN 8 are separate prerequisites. Open About for diagnostics.

On first launch, choose CPU or NVIDIA processing, then your score view, metronome, count-in and album artwork preferences. **Skip for now** leaves the wizard available on the next launch. Existing LowKey.json files skip setup. Choose **ⓘ About LowKey** in the header to see the version, inspect components and **Check for updates**. Only this button contacts GitHub for release information. It opens a link for manual download when a newer stable version exists.

Close LowKey before installing an upgrade in the same directory. Uninstalling from Windows Settings leaves your library and configuration in place. A new installation in another directory starts with its own library. Back up your portable folder before migrating. Development signatures are untrusted. Check the release notes for signing status.

**Portable ZIP**

1. From [Releases](https://github.com/viperx77/LowKey/releases), choose **LowKey-vX.Y.Z-win-x64.zip** when available. GitHub's automatic source archives require a Rust build. Compare the ZIP's SHA-256 with the attached SHA256SUMS.txt using `Get-FileHash`.
2. Extract into a writable folder and run **LowKey.exe**. The standard ZIP contains the CPU model and DirectML. Import **assets/A Minor Scale.mp3** to try it.
3. Choose **Settings** in the library to customize LowKey. To upgrade, close LowKey, back up your folder, and extract the standard ZIP into it. Keep your existing LowKey.json, Library and Guides. The packages omit these paths.
4. For optional NVIDIA acceleration, extract the matching **cuda-addon.zip** into the same folder so **gpu** sits next to LowKey.exe. Install CUDA 12 and cuDNN 8 separately and configure **paths.cuda_libraries** as described under [Stem separation](#stem-separation).
5. For optional Rocksmith playback, open **Settings → Rocksmith → Install audio decoder**.

See [Releasing LowKey](https://github.com/viperx77/LowKey/blob/main/RELEASING.md) for automated builds, version tags and draft releases. See [third-party notices](THIRD-PARTY.md) for dependencies.

## Build from source

Install stable Rust for Windows x64 (MSVC), Visual Studio C++ Build Tools and the Windows SDK. Run these commands in PowerShell from the repository root. The first build needs network access for dependencies.

```powershell
cargo build --release --locked
Copy-Item target/release/lowkey.exe LowKey.exe
Copy-Item target/release/DirectML.dll .
```

- **Audio separation** requires [HTDemucs ONNX](https://huggingface.co/StemSplitio/htdemucs-onnx). Place `htdemucs.onnx` beside LowKey.exe. Check its SHA-256 with `Get-FileHash .\htdemucs.onnx` against the value in [Local operation and source](#local-operation-and-source).
- **Optional NVIDIA acceleration** uses a second Rust build and separate model and runtime files. See [Stem separation](#stem-separation).
- **Optional Rocksmith audio** requires [vgmstream for Windows](https://github.com/vgmstream/vgmstream/releases/tag/r2168). Extract the CLI and its DLLs into `vgm/`. See [Rocksmith search](#rocksmith-search) for song requirements.

The repository excludes models, installed runtimes, personal settings and personal music libraries. Keep custom song and guide folders outside the checkout or add them to `.git/info/exclude` before staging changes.

### Tests

Run the following from the repository root with Node.js installed. The browser logic tests use Node's built-in modules. Two optional tests for local Rocksmith files are skipped by default.

```powershell
cargo test --release --locked
Get-ChildItem tests/*.cjs | ForEach-Object { node $_.FullName; if ($LASTEXITCODE) { throw $_.Name } }
cargo build --release --locked --manifest-path gpu/Cargo.toml
```

## Start practicing

Double-click **LowKey.exe**. Keep DirectML.dll and htdemucs.onnx beside it. Your default browser opens a local page. If it doesn't open, copy the address from the console into Chrome or Edge. Close the console to shut down the app.

1. Click **Choose audio file** and open `assets/A Minor Scale.mp3`, or drop your own recording onto the page. Setup suggests CPU unless NVIDIA components are detected. GPU mode falls back to CPU. The default file size limit is 150 MB. Very long files can exhaust memory.
2. Press **Space** or click **Play** to start or pause. Press **W** to stop and return to 0:00. The **Go to start** button to the left of Play jumps to 0:00 and keeps playing if playback is active. Use Solo bass to study the line, or Mute bass to play with the other instruments. Open **Mix** to adjust the bass, band and click volumes. Use the speed menu to slow down. Click anywhere in a measure to jump to that time.
3. Drag across the score in either direction, including across rows, to set A and B and enable Loop. The purple band stays visible while the passage repeats. If paused, press Space to start. Press Escape during a drag to cancel. You can also set A and B with the buttons. Click Loop to toggle the selection off or back on. Seeking outside the selection turns looping off.
4. For a bar of clicks before playback, check **[1-bar count-in](#one-bar-count-in)** in the player. Check the time signature and beat counter beside the metronome. Open **Timing** and use **Beat 1 here** at a downbeat to align the bar lines. Speed changes playback.
5. Choose **Tab only**, **Bass clef** or **Both** above the score. New imports start in Tab only by default. Choose **Export → Print score** to print the current view. A fret in parentheses continues the previous note without a new pluck.
6. Under **Score → Fingering**, try **Auto**, **Favor open strings**, **Favor fretted notes** or **Near fret 5**. Auto plans hand position across open strings and gives matched reference frets priority. The other choices can override those frets. Imported Rocksmith charts start on **Original chart**. Each song remembers its selection. All choices preserve pitch and playback timing.

### Player controls

Playback, speed, solo, mute, metronome, count-in and loop controls stay on the player. Switch between tab and staff above the score. Open a panel for more options and click its button again to close it.

| Control | What you can adjust |
| --- | --- |
| **Mix** | Bass, band and metronome levels |
| **Timing** | Time signature, BPM, downbeat, beat offset and highlight sync |
| **Score** | Rhythm detail, fingering, octave correction and technique markings |
| **References** | Reference PDF, Rocksmith search and text tab |
| **?** | Keyboard and mouse shortcuts |
| **Export** | Save individual WAV stems or print the current score |

### Album art for imported audio

**Find album art when importing audio** is on by default. LowKey sends cleaned filename search terms to Deezer and requests cover JPEGs from its image service using Windows curl. The file path, recording and duration stay on this computer. Disable the checkbox on the library page to skip automatic searches. Rocksmith artwork still comes from local files.

For best results use Artist - Title.mp3 or 01 - Artist - Title.flac. Title-only files also work. The app compares track length locally and saves clear matches automatically. If several versions fit, choose a result. You can keep playing while lookup runs or when offline.

For existing audio imports open **Find album art** under the title and choose **Search Deezer**. To fix a match, use **Change album art** or restore the original filename. Each saved .album file in Library contains the JPEG and display metadata. Removing the library entry removes this copy too. Original files are unchanged.

### Slides, slaps and pops

Open **Score** and check **Techniques**. Rocksmith charts with companion data use the supplied technique flags, including in full-mix mode. For audio transcriptions, LowKey scans the isolated bass on first open and caches its estimates beside the saved track. No new separation is needed. Charts without companion data or isolated bass support manual marks.

Read the marks above each note. **S** means slap and **P** means pop. A rising slash (/) or falling slash (\) to the left of the dot or letter shows a slide into the note. A slash to its right shows a slide out. In combined view both parts share one set of marks.

Right-click a note to add, change or clear its attack and either slide. **Save** remembers the edit with this song. **Reset** restores the estimate for that note. Hiding Techniques keeps edits intact.

These are listening aids. The detector looks for continuous pitch motion and brief, bright impacts. It uses register and attack intensity to distinguish slap from pop. Picking, bends, percussion bleed and softened attacks after separation can lead to incorrect or missing marks.

### Reference PDFs and octave correction

Open any song and choose **References → Import reference PDF**. Use a single bass part. The default limits are 25 MB and 60 pages. Four-string tab with selectable numbers works best. For imported audio, use standard tuning. For Rocksmith, use the chart's tuning. The local reader can also estimate pitches from filled noteheads on a clear bass-clef staff. Scans, multiple instruments, chords, unusual layouts, accidentals and hollow notes can cause missed or incorrect matches. Check the match count before relying on the result.

**Use PDF reference** changes the displayed octave on matched attacks. **Auto** fingering also follows matched tab positions. Existing pasted and Rocksmith reference matches have priority. **Guide rhythm** appears for evenly spaced measures where the reader can suggest 4/4 placement. LowKey checks that spacing against the recording. Rocksmith charts keep their beat map and **Original chart** bypasses PDF guidance. Playback and highlights always use the recorded attacks.

The original PDF and matches are stored together in Library beside the song as a .pdfref file. **Download PDF** retrieves that copy. Removing the song also removes its saved PDF. **Remove PDF** leaves the song intact.

For detected audio, **Auto octave correction** is optional and starts off. It checks for isolated octave jumps between close neighbors and skips reference matches. The earlier section-based guide pauses automatic correction. Clear both octave and PDF options to compare with detected notes. No stem reprocessing is needed.

PDF rendering uses Mozilla PDF.js 5.4.624 bundled locally under the Apache 2.0 license in pdfjs/LICENSE.

## Configuration

Open **Settings** in the library. All options are editable here. **Save changes** refreshes the library and applies the changes immediately, except for startup options. **Reset section** restores the defaults for the selected category. Cancel discards unsaved edits. Switching libraries leaves your music in the original folder. Saved songs retain their own practice preferences.

Use **Browse** to select local folders or files, or type a path. Relative paths start beside LowKey.exe except the GPU model, which starts in the GPU add-on folder. Windows asks for confirmation before changing executable and library loading locations. Only select locations you trust.

LowKey stores settings in `LowKey.json`. [LowKey.example.json](LowKey.example.json) lists the defaults. If you edit the file outside LowKey, restart the application.

- **rocksmith** — Set `songs_folder` to the parent folder containing your **decrypted and unpacked** Rocksmith songs. Use `reference_folders` for additional locations to search while practicing. Set `scan_depth` to a value from 1 to 64. Changing the path of a chart can affect how LowKey recognizes it.
- **paths** — Choose the library, guides, decoder, models, GPU worker folder and CUDA libraries. Changing `library` selects another catalog. It does not move the existing songs. Use trusted locations for executables and DLLs.
- **separation** — Choose `cuda` (automatic CPU fallback) or `cpu`. Set `threads` from 1 to 256 and `shifts` from 1 to 32. More shifts take longer.
- **imports** — Set audio size in MB (1–2000), PDF size in MB (1–200) and PDF pages (1–500). The saved album art checkbox takes priority over `find_album_art`.
- **practice** — Choose a view (`tab`, `staff`, `both`), rhythm (`simple`, `detail`) and fingering (`auto`, `low`, `fretted`, `fifth`). Rocksmith charts start with original fingering. Set `practice.count_in` to `true` to enable the one-bar count-in by default. You can also set the metronome, click volume (0–100), automatic scrolling and technique markings. Saved song preferences take priority.
- **startup** — Set `port` to 0 for an available local port or specify a fixed port. Set `open_browser` to false to open the console address yourself.

Missing settings use built-in defaults. Without the file, LowKey uses local Rocksmith and References folders. Invalid settings stop startup with an error in the console. Run `.\LowKey.exe` from PowerShell to read the error if the window closes.

## Stem separation

If the bass stem is unusually quiet, LowKey can retry with the left and right channels mixed to the center before separation. It keeps the retry only if the bass level improves substantially and the duration is unchanged. **Centered mix** in the player identifies this result. A **Very little bass detected** message means the bass remains weak.

Choose **Stem separation** in the library or open the sliders icon beside **Import track** in the player. The selection applies to new audio imports and **Import with stems**. Select **CPU** to leave the GPU free. **NVIDIA GPU (Auto)** starts a separate Rust worker and retries on CPU if the worker fails. The player summary shows the engine used. Existing songs open from the library without reprocessing. Decoding, spectral transforms, score analysis and playback still use the CPU.

If no explicit location is configured, LowKey checks the bin folders under CUDA_PATH and CUDA_PATH_V12_* for both cublas64_12.dll and cudnn64_8.dll. Choose their shared directory in **Settings → Separation → CUDA libraries**. The CUDA worker loads NVIDIA CUDA 12 and cuDNN 8 DLLs using `paths.cuda_libraries`. LOWKEY_CUDA_LIB or the older BASSROOM_CUDA_LIB environment variable overrides that path. Without the libraries, the app falls back to CPU.

The worker has its own Cargo project under gpu. Build with `cargo build --release --locked` from that folder and place `gpu/target/release/lowkey-cuda.exe`, `core.onnx` and the CUDA runtime package’s `onnxruntime*.dll` files together in `gpu/`. The bundled charon-audio source adds a CUDA provider, limits its memory arena to 4 GiB, and loads ONNX Runtime dynamically. License files are included. The [CUDA runtime package](https://github.com/microsoft/onnxruntime/releases/tag/v1.18.0) is the Microsoft Windows x64 CUDA 12 build. The [split HTDemucs model](https://huggingface.co/FixedSeed/lattice-audio) has SHA-256 9625346f2f6e6e1e9c99f6893a5ee5bbbd78778b9fb941b2d9bf63eca7cbee7f.

## Rocksmith search

**Before importing a song, you must decrypt and unpack its Rocksmith `.psarc` archive.** LowKey does not decrypt archives. An encrypted package may appear in reference searches by filename, but LowKey cannot use its chart or audio directly.

In the library, open **Settings → Rocksmith**. Turn on **Enable Rocksmith search and import**, click **Browse** beside **Song root folder**, and choose the parent of your unpacked songs. Add any extra reference folders for practice searches. For audio, choose **Install audio decoder** to download and verify vgmstream from GitHub, or browse to an existing vgmstream-cli.exe. Select **Save changes**. Turning off Rocksmith hides the search and prevents new imports while keeping saved songs.

Keep each song’s folder structure intact. For example, if a song is in `Rocksmith/2minutes_p`, set `rocksmith.songs_folder` to `Rocksmith`. Select **Save changes**. If you only added songs to the existing folder, select **Rescan**.

On the main page, expand **Rocksmith** to browse the configured `rocksmith.songs_folder`. Search by folder name, artist, title or chart filename. Each chart in a multi-song folder has its own result. Folders with no usable bass chart remain visible. **Show all folders** clears the search and **Rescan** picks up changes. Inside a practice song the broader reference search is still available.

### Songs in decrypted and unpacked folders

Expand **Rocksmith** and search for **2 Minutes to Midnight**. Choose **Open full mix** to save the included recording and bass chart right away. For independent bass and band controls choose **Import with stems**. This creates a separate library entry and runs local source separation, which can take several minutes. Both options use the original chart for the score and the recorded beat map for the metronome. Use **Compare bass** when practicing an existing audio transcription to apply matching standard-tuning fret positions and timing hints.

The folder reader looks for a bass JSON manifest under manifests, a readable bass SNG under songs/bin/generic and one full-length mono or stereo WEM under audio/windows, optionally paired with a short preview. Packages with multiple full songs can still provide reference charts when their audio mapping is ambiguous. LowKey converts the audio to 44.1 kHz for playback and stem separation. It can trim extra silence beyond the chart duration while keeping the lead-in intact. No original files are changed. Use **Rescan** to pick up new folders. The catalog can show a chart before its contents are validated on opening.

The main search shows compatible DXT1 album covers. **Preview** plays the local preview WEM when available. Click again to stop. The song bank identifies the preview, with a smaller-file fallback for packages with two clearly different recording sizes.

### Rocksmith practice controls

Open an existing library chart once with the source drive connected. LowKey looks for a matching arrangement and verifies its full note times, strings and frets before saving extra data and artwork alongside the library track. If the source cannot be found, open the song from Rocksmith search. Unavailable companion data leaves the saved score playable. Removing a library entry removes its cached companion data.

* **Difficulty** switches between the available Easy, Medium and Full versions without changing audio or loop times. Easy and Medium use the chart's per-phrase levels. Full uses maximum phrase difficulty. Technique edits are saved separately by level. Switch to Full for reference PDFs.
* Choose a named section to jump there. **Loop section** sets A and B to its boundaries. Use the existing Loop button to stop repeating. Press Space if playback is paused.
* Double stops display the chart's simultaneous frets and pitches together. The supplied fingering for these attacks takes priority over alternate fingering choices.
* **Techniques** shows chart articulation marks. Hover over a slide for direction and the chart's destination fret where available. Dashed strokes indicate unpitched slides. Compact labels simplify simultaneous effects and bends.
* **Vocals** shows local timed vocal cues. **Guitar chords** shows a recent named chord and the next change from the rhythm arrangement, falling back to lead when necessary. These controls appear only when the data exists. Chord labels are cues, not a complete harmonic analysis.

The written rhythm uses a sixteenth-note grid. Short attacks without sustain have estimated written lengths. Chart imports use recorded beat positions and measure boundaries when available. The denominator is inferred from the grouping. A six-marker bar is interpreted as 6/8. Connect the source drive when opening an older chart for the first time to retrieve the measure markers.

WEM decoding uses [vgmstream r2168](https://github.com/vgmstream/vgmstream/releases/tag/r2168). Keep the vgm folder with the executable. See vgm/COPYING for licensing. The reader follows the [SNG field layout](https://github.com/sandiz/psarcjs/blob/master/src/sngparser.ts).

### Search and compare

Expand **Rocksmith** in the library or choose **References → Rocksmith** in the player. Search for a filename, artist, title or pack name. LowKey groups duplicate file codes and shows their locations under **Show paths**. The in-song search uses the configured Rocksmith folders. Use **Rescan** after adding files. You can also put compatible .sloppak files in a References folder next to LowKey.exe.

Open the recording you want to practice. Under **Rocksmith**, adjust the prefilled title or select **Show all playable references** to clear the search and list usable bass parts. Select **Compare bass** on the matching recording. Review the match count, then select **Apply reference**. LowKey saves matched string and fret choices and written timing guidance with that song. It replaces an applied text tab. **Remove reference** restores automatic transcription. The original audio, detected notes and Rocksmith files are unchanged.

Protected .psarc packages are searchable by filename and pack folder only. Artist and title searches work best with descriptive names or a matching readable .sloppak file. LowKey reads the latter's manifest and standard-tuning bass arrangement. It compares pitch sequences and allows a difference in starting time. Only notes agreeing in pitch and timing are eligible. Chords, different recordings and changes in tempo may reduce matches. Playback stays on the recording's clock.

## Reference tab and rhythm

Open a song and choose **References → Reference tab**. Edit the artist and title, then choose **Search Ultimate Guitar**. The link opens a search in a new tab. Compare bass versions by ratings and vote counts. LowKey does not fetch the results. Paste your chosen plain-text tab into the box and click **Apply tab**, or load a local text file. Keep the original spacing and use four rows in order starting with G|, D|, A| and E|. Use single notes in standard tuning and at least three pitches. If a full chart is too long or contains extra markings, paste a shorter section.

The status line reports how many pitches matched and where the best passage starts. Matching notes use the supplied string and fret. Repeated sections may align to the first occurrence. Unmatched notes retain their detected pitch and use estimated fingerings that favor smaller hand movements. **Guide rhythm from tab spacing** can refine the written rhythm when evenly spaced 4/4 bars agree closely with the recording. Leave it off for free-form spacing. The audio and highlight clock stay unchanged.

**Simple** rhythm marks short, regularly spaced notes with staccato dots where possible. **Detailed** keeps shorter note values and rests. The selected rhythm, applied tab and guidance setting are saved with the song. **Clear tab** removes the saved reference and restores automatic fingering.

## One-bar count-in

Check **1-bar count-in** beside the mix controls, then press **Play** or **Space**. LowKey counts one bar before starting or resuming from the current position. The beat display shows your place in the count. Playback time stays still until the count finishes.

- The count-in is off by default. LowKey remembers your choice for each song.
- The count follows the local tempo, time signature and playback speed. You hear four clicks in 4/4, three in 3/4 and two dotted-quarter clicks in 6/8. The first click is accented.
- Use **Mix → Click** to adjust volume. Leave the **Metronome** off for clicks only during the count-in.
- Press **Space** or **Escape** to cancel the count. **W** cancels and rewinds. A repeating A/B loop continues without another count between passes.

The count-in adds no measures to the score and does not change the audio file. The sample MP3 already contains four opening kicks. Leave **1-bar count-in** off when playing it from 0:00 to avoid counting twice.

## Metronome

Click **Metronome off** to turn it on. Open **Mix** to adjust the **Click** slider independently of the bass and band. Click **Metronome on** to turn it off. Both settings are saved per song.

The metronome follows playback speed and accents beat one. The player shows the current signature, beat and local pulse rate. Compound meters use dotted-quarter clicks, so 6/8 has two clicks per bar and 12/8 has four. The score and metronome share a timing map. Highlight sync only moves the display.

Open **Timing** to adjust the beat grid. For imported audio, Auto checks the bass and backing track for recurring attacks, follows gradual tempo changes and estimates one meter for the song. Older manual tempo adjustments are retained. Choose **Reset beats** to return to the detected map. **½ tempo** and **2× tempo** change how the pulse is counted without changing playback speed. Choose a time signature if the grouping is wrong. Pause or seek to a downbeat and use **Beat 1 here** to align it. Beat shift moves the grid in seconds. Entering a BPM switches to a fixed tempo. Timing controls are saved per song. Tab-spacing rhythm suggestions are limited to 4/4.

## Highlight sync

The highlight follows detected note attacks and releases. Held notes can continue onto another symbol at a beat or bar boundary. BPM and beat offset control the score layout.

Open **Timing** and loop a short phrase with Solo bass on. If the highlight appears before the sound, click **Later +**. If it appears after the sound, click **− Earlier**. Each click moves the display 25 ms along the track. The slider covers two seconds in either direction in 5 ms steps. **Reset** restores automatic timing. Changes apply during playback and are saved per song. The audio, printed rhythms and loop boundaries stay in place. A single offset can compensate for a consistent delay but cannot correct individual transcription mistakes.

## Practice library

LowKey automatically saves the bass, backing track and transcription in the configured library (by default, the Library folder beside the executable). Use **Library** to return to the catalog, search by filename and select **Practice**. Your view, BPM and beat offset are saved per song. Playback position, mixer levels and loops are temporary. Importing an identical file reuses its saved result even if the filename changed.

Allow about 11 MB per minute of audio. Back up the entire Library folder and keep it with the executable when moving the app. Each song needs both its .track and .json files. **Remove** deletes the saved pair after confirmation and leaves your original file alone. Songs processed before the library update need to be imported once again.

## Reading the score

Bass clef is written an octave above sounding pitch, as usual for bass guitar. Tab runs G to E from top to bottom. The actual player may use a different position.

Transcription is a practice draft. It tracks one pitch at a time from the isolated bass with a YIN-style detector and rounds written timing to a sixteenth-note grid. It may miss repeated notes, harmonics, chords, slides, very fast passages, low tunings and tempo changes. Meter and downbeat estimates can be ambiguous with syncopation, swing or sparse drums. Check against the solo stem. Separation can leave traces of other instruments.

## Local operation and source

The Rust executable serves the included HTML, JavaScript and Bravura font on a local loopback port. It temporarily stores the input locally for decoding. No cloud service or Python is required. Use Rust and Cargo with the Windows MSVC build tools and Windows SDK. The build script embeds `assets/LowKey.ico` and version information using the SDK resource compiler. Set `RC` to the full path of rc.exe if installed outside the standard Windows Kits folder. The header and browser tab use `assets/mark.png`. The original artwork is in `assets/LowKey.png`. Run `cargo test --release --locked` and `cargo build --release --locked`. Copy the resulting executable and runtime DLLs from target/release into this folder before launching.

- Rust separation pipeline [charon-audio](https://crates.io/crates/charon-audio/0.1.2) with ONNX Runtime and HTDemucs
- [HTDemucs ONNX model](https://huggingface.co/StemSplitio/htdemucs-onnx) SHA-256 68d0bf16428ef66e692cdff8a9ccf28f1ef3f69440d57e58605a4cc55fcc5e74
- [Bravura font](https://github.com/steinbergmedia/bravura) under the SIL Open Font License, included in OFL.txt
- Rust dependencies and versions appear in Cargo.lock

## License

LowKey's original code is available under the [MIT License](LICENSE). Bundled third-party components retain their own licenses.

- Bravura uses the [SIL Open Font License 1.1](OFL.txt).
- PDF.js uses the [Apache License 2.0](pdfjs/LICENSE).
- The modified charon-audio source is available under [MIT](gpu/vendor/charon-audio/LICENSE-MIT) or [Apache 2.0](gpu/vendor/charon-audio/LICENSE-APACHE).

Separately installed models, decoders and runtimes have their own terms. Keep recordings, scores, game files and personal settings out of contributions. LowKey reads already unpacked, decrypted Rocksmith songs and includes no decryption tools or keys.
