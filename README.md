<p align="center"><img src="icon/HardwareTest-256.png" width="128" alt="Hardware Test's icon: a D-pad and four face buttons"></p>

# Hardware Test

Checks a 3DS's buttons, Circle Pad and C-stick, touchscreen, screens,
speakers and cameras, on the console itself: for a console you've just
bought, or one that has started acting up. An
[AuroraOS](https://github.com/TeamAuroraOS/AuroraOS) app, written in Rust with
[aurora-rs](https://github.com/Belligerently/aurora-rs).

## What it checks

- **Buttons**: a drawing of the console lights each button as you hold it
  and turns it green once it has been pressed (ZL and ZR on a New 3DS). Each
  button's presses are counted; one that counts twice for a single press, a
  sign of a worn contact, turns orange.
- **Sticks**: the Circle Pad and C-stick with their trails and a green line
  for how far each reaches, all the way round. It should be a circle; a
  worn stick falls short. Let go and each should read 0, 0; one that
  doesn't is drifting.
- **Touch**: draw across the bottom screen and look for gaps or jumps in the
  lines, or tap nine targets to see how far off a tap lands, in pixels.
- **Screens**: ten patterns fill both screens at once (white, black, red,
  green, blue, grey, grey steps, colour bars, a checkerboard, a grid), for
  dead pixels, backlight bleed and banding.
- **Sound**: a tone from the left speaker, the right and both, and a sweep
  from 60 Hz to 12 kHz in which rattles and buzzing stand out.
- **Camera**: the inner or outer camera live, with its frame rate, and a
  photo saved as a BMP in `sdmc:/Aurora/Apps/C/HardwareTest/`.

Nothing is sent anywhere.

## Using it

Copy `HardwareTest.bin` to `sdmc:/Aurora/Apps/C/` and start it from the Home
Menu (sound needs an app started there). Pick a page with the tabs at the top
of the bottom screen; **hold START** to quit, since a short press is part of
the button test.

## Building

Needs Rust with `rustup target add armv5te-unknown-linux-gnueabi`,
devkitARM, and an AuroraOS checkout:

```sh
AURORA=~/AuroraOS ./build.sh
```

That makes `build/HardwareTest.bin` with both icons: the 1-bit
`HardwareTest.icon` and the colour one `tools/mkicon.py` draws and embeds
(`python3 tools/mkicon.py png out.png 256` for a big one). The speaker tones
in `romfs/` come from `tools/mktones.py` and AuroraOS's `sdk/qoaconv.py`:

```sh
python3 tools/mktones.py /tmp/tones
for n in left right both sweep; do python3 ~/AuroraOS/sdk/qoaconv.py /tmp/tones/$n.wav -o romfs/$n.qoa; done
```

## License

GPL-3.0, like AuroraOS.

<p align="center">Built with Aurora RS</p>
<p align="center"><a href="https://github.com/Belligerently/aurora-rs"><img src="https://raw.githubusercontent.com/Belligerently/aurora-rs/main/assets/logo.png" width="320" alt="Aurora RS"></a></p>
