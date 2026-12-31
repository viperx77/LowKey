# Your first practice session

[Back to LowKey](../README.md) · [Build and setup](../README.md#build-from-source) · [Fix timing](#fix-timing)

[Download A Minor Scale.mp3](https://raw.githubusercontent.com/viperx77/LowKey/main/assets/A%20Minor%20Scale.mp3) or use `assets/A Minor Scale.mp3` from the repository. Count four quarter-note kicks before playing. The bass enters at 0:02.5 and plays the A natural minor scale up and down twice at 96 BPM in 4/4. The kick continues on every beat for the full 22.5 seconds.

The first four kicks count 1, 2, 3, 4. The bass enters on beat 1 of measure two. If an older manual setting changes the count, open **Timing** and choose **Reset beats**.

## Set your preferences

Open **Settings** in the library to change practice defaults, audio processing, folders, import limits and startup behavior. Under **Rocksmith**, enable search and choose the parent folder containing your decrypted and unpacked songs. Select **Install audio decoder** for audio playback, or browse to an existing vgmstream CLI. Click **Save changes** and expand Rocksmith in the library to search.

## 1. Import a recording

Start **LowKey.exe** and leave the console open. Click **Choose audio file** (or **Import track** if you have saved songs) and select `A Minor Scale.mp3`. You can also drag the MP3 onto the page.

![LowKey start screen with the audio file picker and stem separation menu](images/import.png)

**NVIDIA GPU (Auto)** falls back to the CPU if the GPU worker is unavailable. Keep the tab open while LowKey separates the bass and prepares the score. For a first try, a short clip will get you playing sooner.

The screenshots show album art lookup turned off. If you enable it, LowKey sends the artist and title inferred from the filename to Deezer. The recording stays on your computer.

## 2. Listen and find the notes

Press **Space** to play or pause. Toggle **Solo bass** to hear the part alone, then switch back to the full mix. Set the speed to **0.75×** and leave the **Metronome** off to hear just the recorded pulse with the bass in the full mix. In this example, the original 96 BPM becomes 72 BPM during playback.

![Playback controls with 0.75× speed, metronome off, 4/4 time and Both selected](images/settings.png)

Click **Timing** again to close the panel. Choose **Tab only** to see where to put your fingers, **Bass clef** to read the staff, or **Both** to line them up. Leave **Follow** on to keep upcoming measures in view.

![Four-string tab with fret 2 on the A string highlighted in the second measure](images/tab.png)

Read the tab from left to right. The top line is the G string and the bottom line is E. A **0** means play the open string. In the shaded measure, play the open A string, frets **2** and **3** on A, then the open D string. The bright purple **2** marks the current note.

If a shift feels awkward, try **Favor open strings**, **Favor fretted notes** or **Near fret 5** under **Score → Fingering**. The same pitch can often be played on another string.

### Try the one-bar count-in

Leave **1-bar count-in** unchecked when starting the sample at 0:00. Its first four kicks are part of the recording.

To practice without replaying those kicks, pause and click the first bass note in measure 2. Check **1-bar count-in** beside **Mute bass** and press **Space**. The beat display counts from 1 to 4 before the bass starts. At 0.75× speed, that takes about 3.3 seconds.

Open **Mix** and use **Click** to adjust the volume. You can leave the metronome off. Press **Escape** to cancel the count or **W** to rewind. LowKey saves the checkbox for this song. If you loop a passage, the count plays only when you start or resume playback.

## 3. Loop a measure and play along

1. Click anywhere in the score to hear that point in the recording.
2. Drag from the start to the end of the passage. Release to set **A** and **B** and turn on **Loop**. You can drag across rows.
3. Press **Space** if paused. The wide purple band stays in place while the narrow highlight follows each note.
4. Choose **Mute bass** and play the part yourself over the kick drum. When the passage feels comfortable, move up to **0.9×**, then **1×**.

![Bass clef and tab aligned with a purple loop over measure two and the current note highlighted on both lines](images/practice.png)

Click **Loop** to stop repeating. Clicking outside the selection also turns looping off.

To hear the sample’s recorded kicks again, uncheck **1-bar count-in** and click **Go to start** to the left of Play. Playback continues if the song is playing and stays paused if you paused it. Press **W** to stop and return to 0:00, then **Space** when you’re ready. Both controls keep the A/B markers and switch off any loop that starts after 0:00.

## 4. Correct a technique

Open **Score**, turn on **Techniques**, then right-click a note to open **Note technique**. Use **Attack** to mark a slap or pop. Set **Slide in** and **Slide out** independently. The example marks a slap followed by an upward slide.

![Note technique dialog with Slap selected and an upward slide out](images/technique.png)

Choose **Save** to keep the edit or **Cancel** to leave the note alone. For more guidance, see [Slides, slaps and pops](../README.md#slides-slaps-and-pops) and [Reference PDFs](../README.md#reference-pdfs-and-octave-correction).

## 5. Return to a song

Choose **Library**. Search for **A Minor Scale** and click **Practice** to reopen the saved audio and score without separating the track again.

![Practice library filtered to A Minor Scale, with the Practice button on the right](images/library.png)

The sample stays in MP3 format. Open **Export** and choose **Bass WAV** or **Band WAV** to save a separate audio file. **Print score** uses the notation view you selected.

## Fix timing

Open **Timing** above the score to find the beat grid and highlight sync controls.

| What you notice | What to try |
| --- | --- |
| The click is steady, but beat one lands in the wrong place. | Pause on the downbeat and choose **Beat 1 here**. Check **Time signature** too. |
| The click runs twice as fast or half as fast as the music. | Try **½ tempo** or **2× tempo** in the beat controls. |
| The click sounds right, but the note lights up late. | Under **Highlight sync**, click **Earlier**. Use **Later** if it lights up too soon. Each click adjusts the display by 25 ms. |
| The timing starts right and drifts over the song. | Check the beat rate at the beginning and end. A fixed highlight offset only corrects a constant delay. |

See [Metronome](../README.md#metronome) and [Highlight sync](../README.md#highlight-sync) for details.
