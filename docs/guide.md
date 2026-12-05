# Guide: your first song, step by step

This guide takes you from a blank page to a sketch you can sing from start to finish. You don't
need to read music, know chord names or any music terms. You choose everything by listening, and
Melodílna makes sure the chords fit together.

The guide inside Melodílna walks the same path. Start it with

```sh
melo guide "low tide kitchen"
```

or press `p` on the cover (side A). The guide has eight steps. At the bottom you see "step 3 of 8"
and the keys: `→` next, `←` back, `x` skip, `esc` quit. You can quit any time and nothing is lost:
next time the guide offers to continue exactly where you stopped.

The whole guide uses one made-up example song, "Low Tide Kitchen".

## Before you start

- Run `melo sound` and check that you hear a tone. Without sound you can still go through the
  guide, but you won't hear the loop.
- Have a voice recorder ready on your phone. Melodílna doesn't record yet, so you keep the melody
  on your phone.
- If you like, measure your voice range first: `melo range`. In step 2 the guide then suggests a
  position that is comfortable for you to sing.

## Step 1: mood

Melodílna offers three moods, for example "melancholic", "open" and "dark". Each one is a
different chord progression, but you don't need the chord names: the space bar plays a mood over
and over and you listen.

Pick the one that fits what you want to sing about. For "Low Tide Kitchen", a song about a quiet
morning in the kitchen, "open" fits: it sounds bright and calm.

`j` and `k` (or the arrows) move between moods, `→` chooses the selected one and goes on.

## Step 2: position

The chosen mood plays in a loop. Now you look for how high you want to sing. Hum quietly over the
loop, any melody, and move the loop with `+` (up) and `-` (down). Every press is one small step.

Stop where humming is effortless: you don't croak at the bottom and don't push at the top. If you
measured your range, the guide tells you where it would set the shift, but your ear decides.

## Step 3: theme

Ten minutes of writing without thinking. The default game is "a letter you won't send": you get a
prompt such as *Write a letter you will never send. To: your hometown.* and you write whatever
comes. Don't delete, don't fix, don't judge. You can switch the game before it starts (`j` and
`k`); `enter` starts it.

The tape counter at the bottom counts the time. When you're done (`esc`), the writing is saved and
you mark the four strongest lines with the space bar. Strongest doesn't mean prettiest: these are
the lines where you feel something.

The letter for "Low Tide Kitchen" gave, for example:

```text
the kettle sings before I do
salt on the window from the sea
you left the radio on low
I keep two cups out of habit
the tide goes out without a sound
```

Marked lines:

```text
the kettle sings before I do
salt on the window from the sea
you left the radio on low
I keep two cups out of habit
```

## Step 4: chorus

The chorus is the lines that keep coming back in the song. From the marked lines, pick two you
want to sing again and again. The space bar picks or drops a line, `o` swaps their order.

```text
I keep two cups out of habit
the kettle sings before I do
```

## Step 5: chorus melody

The loop plays and the chorus is shown in large letters. Sing it over the loop again and again.
The first tries will differ from the tenth, and that's fine: a melody settles by singing, not by
thinking. Once it starts coming out the same way, record it on your phone so you don't have to
look for it again tomorrow.

## Step 6: verse

The verse tells the story, the chorus comes back. Write four lines of a verse. `e` opens the
writing, `esc` closes it. On the right are the other marked lines from step 3; `v` takes the
selected one into the verse.

```text
salt on the window from the sea
you left the radio on low
the morning folds its paper wings
and no one calls to say hello
```

Then sing the verse over the loop just like the chorus and record the melody on your phone.

## Step 7: form

The guide puts the song together: verse, chorus, verse, chorus. The second verse stays empty for
now, with a note that you'll write it later. A chord from the chosen progression goes at the start
of every line; you don't type anything. Then the whole song plays with accompaniment. Sing along.

This is how the beginning looks in the file (the chord name in square brackets is only a label,
you don't need to read it):

```text
{start_of_verse: verse 1}
[C]salt on the window from the sea
[C]you left the radio on low
[C]the morning folds its paper wings
[C]and no one calls to say hello
{end_of_verse}
```

Every line plays the whole progression once, so every line starts with the same chord.

## Step 8: done

The sketch is finished. On the cover it shows as "in progress" and counts towards your finished
sketches. The guide tells you how many sketches are left to the gate: more features (recording, a
tuner and others) open after three finished sketches.

`e` opens the song in the editor, `enter` takes you back to the cover.

## What next

The song is an ordinary file, `pisne/low-tide-kitchen/pisen.cho`, and you can keep working on it:

- **Editing the lyrics.** Open the song on the cover with `enter`, start writing with `e`. The
  editor shows only the lyrics and section lines (`── verse 2 ──`). `ctrl+g` puts a chord at the
  cursor and you hear it right away. `esc` saves.
- **The second verse.** In the song view, pick the section "verse 2" with `j` and `k`, open the
  writing and replace the note with four lines.
- **Up and down.** In the song view, `+` and `-` move the whole song by one step. When the shapes
  get hard, the tool suggests a capo.
- **Another progression for a section.** Select a section in the song view and press `p`. Choose a
  mood by listening (space plays it) or build your own progression from chords that fit together.
- **Section length.** `<` and `>` add or remove one pass of the progression in a section.
- **Playing.** Space in the song view plays the whole song section by section. From the shell:
  `melo loop --song 4`.

Whenever a word is unclear, press `?`: every term there has one sentence and a sound example.
