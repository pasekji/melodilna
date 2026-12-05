# The pedal: effects on your voice

The pedal stands in for the box of voice effects you would keep on the floor. The microphone
goes through the effects to the speakers. You stomp with the `f` key anywhere in the interface
(except while writing), choose the effects on side B under the `4` key, and run it from the
shell with `melo pedal`.

Every effect is one that The Beatles, Nine Inch Nails or Marilyn Manson are documented to have
used on a voice. The sources are at the end. The pedal follows the principle, not a particular
device: it sounds in that spirit, not like a copy of a record.

(Czech version: [efekty.md](efekty.md).)

## Wiring

The dry voice, without effects, goes to the speakers straight from the sound card. On the
AudioBox GO that is the Mix knob (the blend of input and playback), with no delay. Melodílna adds
only what the effects make. The way through the computer always takes some time, and a voice a
few dozen milliseconds late would sound like an echo. Reverb and echo don't mind that delay;
they start late in a studio too.

Effects that change the voice itself (radio, distortion, ring modulation, pulsing, rotating
speaker) send the changed voice to the speakers. To hear it without the dry voice under it,
turn the Mix knob to playback and switch on "dry voice from Melodílna too"
(`melo pedal --dry`). With headphones that is the best setting.

The delay depends mostly on the block size in which sound travels to and from the sound card.
It is set in `mistni.toml`:

```toml
[zvuk]
blok = 128
```

In emulated PipeWire with a two-input sound card (measured inside one recording of input and
output) it came out like this:

| `blok` | delay of the pedal |
| --- | --- |
| not set (the device decides) | 53 to 84 ms |
| 256 | about 30 ms |
| 128 | 21 ms |

Smaller blocks mean more work for the computer. All eight effects at once with a block of 128
took 6 % of one core in the emulation. If it crackles, make the block bigger. Your machine will
give other numbers; the emulation is not a real sound card.

## Feedback guard

Without headphones the speakers come back into the microphone. When that loop gets louder, it
howls. The pedal watches the microphone: when it stays louder than −6 dB for more than a second
and a half, the pedal switches itself off and says why. It is a safety net, not a guarantee.
Less reverb and echo, quieter speakers or a microphone turned away from them help. A limiter
also keeps the pedal's output below about −3 dB.

## The effects

The table follows the chain: first the effects that change the voice, then the ones that add
copies of it.

| Effect | Variants | Who used it | Source |
| --- | --- | --- | --- |
| radio (CB radio) | clean, crackly | Marilyn Manson, Holy Wood (2000): a rewired CB radio as the microphone | [9] |
| distortion | grit, full | Nine Inch Nails: a Neve preamp overdriven into a chain of Urei LA3 compressors; Trent Reznor today distorts his vocal only slightly, for grit | [6], [7] |
| ring modulation | low, medium, high | Nine Inch Nails: a Zoom 9030 on vocals, an Eventide H3500 at the end of "Closer" (1994) | [6] |
| pulsing (tremolo) | slow, medium, fast | Marilyn Manson, Antichrist Superstar (1996): an Electro-Harmonix Pulse Modulator on the vocal | [8] |
| rotating speaker (Leslie) | slow, fast | The Beatles, 6 April 1966: Lennon's vocal through the Leslie speaker of a Hammond organ | [3] |
| double (ADT) | tight, wide | The Beatles, spring 1966: ADT, made for them at Abbey Road by Ken Townsend | [1], [2] |
| tape echo | short, on the beat, long | The Beatles, 1964: the STEED tape echo on George Harrison's vocal | [4] |
| reverb | room, chamber, hall | The Beatles: the Studio Two echo chamber at Abbey Road, most famously on Lennon's vocal in "A Day in the Life" | [5] |

### Radio

Only the middle of the voice stays (400 to 2,800 Hz; crackly keeps only 650 to 2,100 Hz) and it
is overdriven. According to Mix, producer Dave Sardy recorded Manson's vocals for Holy Wood
through, among other things, a rewired CB radio [9].

### Distortion

**Full** follows what Sean Beavan describes in Sound On Sound as Trent's distortion sound: a
Neve 1073 preamp into a Urei LA3 compressor, through a gate into another LA3, sometimes four
LA3s turned all the way up. It was recorded distorted, with no clean track [6]. **Grit** matches
how Trent Reznor describes his vocal treatment today: only slightly distorted, for grit [7].

### Ring modulation

The voice is multiplied by another tone (40, 160 or 600 Hz) and sounds metallic. Beavan says
they used a Zoom 9030 a lot for vocal effects with ring modulation and distortion, and that the
buzzing, ring-modulator-like vocal at the end of "Closer" came from an Eventide H3500 [6].

### Pulsing

The voice gets quieter and louder in a soft square wave (3, 6 or 11 times a second) until it is
chopped into pulses. In an interview for EQ magazine (July 1998), Beavan says the vocal of
"Dried Up, Tied and Dead to the World" on Antichrist Superstar goes through an old
Electro-Harmonix Pulse Modulator [8].

### Rotating speaker

It imitates a Leslie speaker: the horn spins, so the voice wavers in pitch (the Doppler effect)
and in strength. The speed changes gradually, like a real rotor (slow is 0.8 turns a second,
fast 6.7). On 6 April 1966 Lennon's vocal in the second half of "Tomorrow Never Knows" went
through the Leslie speaker of a Hammond organ; the engineers had to break into the circuitry to
do it [3].

### Double

Artificial double tracking (ADT) was invented in spring 1966 by Ken Townsend at Abbey Road, at
Lennon's request, so the Beatles would not have to sing every vocal twice [1], [2]. The second
copy came from a second tape machine, usually 8 to 12 ms later, and an oscillator varied its
speed, so the delay and the pitch wandered slightly [1]. The pedal does the same: a copy 8 ms
(tight) or 12 ms (wide) late, wandering slowly. On Revolver (1966) most double-tracked vocals
use ADT [2]. Note: through the speakers the copy comes later by the computer's delay as well,
so the double sounds looser than in a studio.

### Tape echo

The repeats get darker and wobble slightly, as on tape. Short is 120 ms (slapback), on the beat
lasts one beat of the loop's or the open song's tempo, long is 420 ms. At Abbey Road the
technique was called STEED: tape delayed the signal and fed it into the echo chamber with
feedback, so the repeats piled up [4]. Mark Lewisohn describes a vast amount of it on George
Harrison's vocal in "Everybody's Trying to Be My Baby" (1964) [4]. That is why the pedal also
sends the echo into the reverb.

### Reverb

The Studio Two echo chamber at Abbey Road is a former air-raid shelter: the sound is played
into the room, bounces off hard walls and pillars, and microphones pick it up again. It is most
famously heard on Lennon's vocal in "A Day in the Life" [5]. The pedal imitates it with the
Freeverb algorithm (Jezar at Dreampoint) in three sizes: room, chamber and hall.

## What the pedal leaves out, and why

- **Vocoder.** According to Stereogum (as cited on Wikipedia), Manson's voice goes through a
  vocoder in the second half of "Cryptorchid" [10]. A vocoder needs a second sound for the voice
  to play, which is too much for a pedal. That sound could one day be the loop.
- **Chorus and pitch shifting.** Beavan says Trent Reznor wants neither chorus nor pitch
  shifting on his voice [6], so they are not here as Nine Inch Nails effects.
- **Pitch correction (autotune).** It would hide exactly what Echo trains.

## Effects on a recording

```sh
melo pedal --file voice.wav --wav with-effects.wav --effects distortion=full,reverb=chamber
```

The result includes the dry voice and three seconds to ring out. It works without a sound
device too.

## Settings

Effects, variants and amounts are saved in `mistni.toml` (the `[pedal]` section), because what
sounds good depends on the room and the speakers. The keys stay Czech: `zapnuto` (on), `druh`
(variant), `mnozstvi` (amount, 0 to 10), `hlasitost` (level), `suchy` (dry voice). The pedal
always starts switched off until you stomp.

```toml
[pedal]
hlasitost = 7
suchy = false
echo = { zapnuto = true, druh = "v-rytmu", mnozstvi = 4 }
dozvuk = { zapnuto = true, druh = "sal", mnozstvi = 4 }
```

## Sources

1. Abbey Road Studios: [Inside Abbey Road: Artificial Double Tracking](https://www.abbeyroad.com/news/inside-abbey-road-artificial-double-tracking-2530)
2. Wikipedia: [Automatic double tracking](https://en.wikipedia.org/wiki/Automatic_double_tracking) (citing George Martin, *All You Need Is Ears*, 1979, and Mark Lewisohn, *The Complete Beatles Recording Sessions*, 1988)
3. The Beatles Bible: [Recording: Tomorrow Never Knows, 6 April 1966](https://beatlesbible.com/1966/04/06/recording-tomorrow-never-knows) (citing Lewisohn)
4. Wikipedia: [Send tape echo echo delay](https://en.wikipedia.org/wiki/Send_tape_echo_echo_delay) (citing Lewisohn and Kehew & Ryan, *Recording The Beatles*)
5. Abbey Road Studios: [Studio Two Echo Chamber #GearThatMadeUs](https://www.abbeyroad.com/news/studio-two-echo-chamber-gearthatmadeus-3114)
6. Sound On Sound: [Classic Tracks: Nine Inch Nails "Closer"](https://www.soundonsound.com/techniques/classic-tracks-nine-inch-nails-closer) (Sean Beavan)
7. Soundtoys: [Process: Nine Inch Nails](https://www.soundtoys.com/resource/process-nine-inch-nails/) (Trent Reznor)
8. MansonWiki: [Sean Beavan Interview, EQ, July 1998](https://manson.wiki/Interview:1998/07_Sean_Beavan_Interview_-_Analog_Abuse_%26_Digital_Depravity) (transcript)
9. Mix: [Blood on the Pavement](https://www.mixonline.com/recording/blood-pavement-375242) (Robert Hanson, 1 March 2001)
10. Wikipedia: [Antichrist Superstar](https://en.wikipedia.org/wiki/Antichrist_Superstar) (citing Stereogum)
