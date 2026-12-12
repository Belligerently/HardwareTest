#!/usr/bin/env python3
"""The speaker test's sounds, as WAV files for sdk/qoaconv.py:

    python3 tools/mktones.py DIR     left.wav, right.wav, both.wav, sweep.wav

A 523 Hz tone in pulses (left, right, both), and a sweep from 60 Hz to
12 kHz over eight seconds in both speakers, at the 3DS's 32,728 Hz.
Needs only the Python standard library.
"""
import math, os, struct, sys, wave

RATE = 32728


def write(path, frames):
    with wave.open(path, "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(b"".join(struct.pack("<hh", int(l * 26000), int(r * 26000)) for l, r in frames))


def pulses(left, right):
    out = []
    for i in range(int(RATE * 2.4)):
        t = i / RATE
        k = t % 0.6
        env = min(1.0, k / 0.01, (0.4 - k) / 0.01) if k < 0.4 else 0.0
        v = math.sin(2 * math.pi * 523.25 * t) * max(env, 0.0)
        out.append((v if left else 0.0, v if right else 0.0))
    return out


def sweep():
    out, phase, n = [], 0.0, int(RATE * 8)
    for i in range(n):
        f = 60 * (12000 / 60) ** (i / n)
        phase += 2 * math.pi * f / RATE
        env = min(1.0, i / 300, (n - i) / 300)
        v = math.sin(phase) * env * 0.8
        out.append((v, v))
    return out


d = sys.argv[1]
os.makedirs(d, exist_ok=True)
write(os.path.join(d, "left.wav"), pulses(True, False))
write(os.path.join(d, "right.wav"), pulses(False, True))
write(os.path.join(d, "both.wav"), pulses(True, True))
write(os.path.join(d, "sweep.wav"), sweep())
