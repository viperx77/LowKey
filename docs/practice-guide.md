# Your first practice session

[Back to LowKey](../README.md) · [Build and setup](../README.md#build-from-source) · [Fix timing](#fix-timing)

[Download A Minor Scale.wav](https://raw.githubusercontent.com/viperx77/LowKey/main/assets/A%20Minor%20Scale.wav) or use `assets/A Minor Scale.wav` from the repository. This 40-second exercise plays the A natural minor scale up and down four times at 96 BPM in 4/4. The last two beats of each pass repeat the low A.

The demo contains synthesized bass alone. Keep the metronome on when you mute the bass to practice on your own. To play along with a band, import a full recording instead.

## 1. Import a recording

Start **LowKey.exe** and leave the console open. Click **Choose audio file** or drop an MP3, WAV or FLAC onto the page. If you already have saved songs, use **Import track**.

![LowKey start screen with the audio file picker and stem separation menu](images/import.png)

**NVIDIA GPU (Auto)** falls back to the CPU if the GPU worker is unavailable. Keep the tab open while LowKey separates the bass and prepares the score. For a first try, a short clip will get you playing sooner.

The screenshots show album art lookup turned off. If you enable it, LowKey sends the artist and title inferred from the filename to Deezer. The recording stays on your computer.

## 2. Listen and find the notes

Press **Space** to play or pause. Choose **Solo bass** to hear the part clearly. Set the speed to **0.75×** and turn on the **Metronome**. In this example, the original 96 BPM becomes 72 BPM during playback.

![Playback controls with 0.75× speed, metronome enabled, 4/4 time and Both selected](images/settings.png)

Choose **Tab only** to see where to put your fingers, **Bass clef** to read the staff, or **Both** to line them up. Leave **Follow** on to keep upcoming measures in view.

![Four-string tab with fret 3 on the D string highlighted in the second measure](images/tab.png)

Read the tab from left to right. The top line is the G string and the bottom line is E. A **0** means play the open string. In the shaded measure, play frets **2** and **3** on D, then **0** and **2** on G. The bright purple **3** marks the current note.

If a shift feels awkward, try **Favor open strings**, **Favor fretted notes** or **Near fret 5** under **Fingering**. The same pitch can often be played on another string.

## 3. Loop a measure and play along

1. Click anywhere in the score to hear that point in the recording.
2. Drag from the start to the end of the passage. Release to set **A** and **B** and turn on **Loop**. You can drag across rows.
3. Press **Space** if paused. The wide purple band stays in place while the narrow highlight follows each note.
4. Choose **Mute bass** and play the part yourself. When the passage feels comfortable, move up to **0.9×**, then **1×**.

![Bass clef and tab aligned with a purple loop over measure two and the current note highlighted on both lines](images/practice.png)

Click **Loop** to stop repeating. Clicking outside the selection also turns looping off.

## 4. Correct a technique

Turn on **Techniques**, then right-click a note to open **Note technique**. Use **Attack** to mark a slap or pop. Set **Slide in** and **Slide out** independently. The example marks a slap followed by an upward slide.

![Note technique dialog with Slap selected and an upward slide out](images/technique.png)

Choose **Save** to keep the edit or **Cancel** to leave the note alone. For more guidance, see [Slides, slaps and pops](../README.md#slides-slaps-and-pops) and [Reference PDFs](../README.md#reference-pdfs-and-octave-correction).

## 5. Return to a song

Choose **Library**. Search by name and click **Practice** to reopen the saved audio and score without separating the track again.

![Practice library with three example exercises, a search box and a Practice button for each saved entry](images/library.png)

Use **Bass WAV** or **Band WAV** in the player to export a stem. **Print score** uses the notation view you selected.

## Fix timing

| What you notice | What to try |
| --- | --- |
| The click is steady, but beat one lands in the wrong place. | Pause on the downbeat and choose **Beat 1 here**. Check **Time signature** too. |
| The click runs twice as fast or half as fast as the music. | Try **½ tempo** or **2× tempo** in the beat controls. |
| The click sounds right, but the note lights up late. | Under **Highlight sync**, click **Earlier**. Use **Later** if it lights up too soon. Each click adjusts the display by 25 ms. |
| The timing starts right and drifts over the song. | Check the beat rate at the beginning and end. A fixed highlight offset only corrects a constant delay. |

See [Metronome](../README.md#metronome) and [Highlight sync](../README.md#highlight-sync) for details.
