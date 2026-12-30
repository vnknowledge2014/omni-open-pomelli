#!/usr/bin/env python3
"""Generate broadcast-ready Apple-keynote and Feature Demo stereo WAV soundtracks.

Uses pure Python stdlib (math, wave, struct, random) for deterministic output.
Run ffmpeg loudnorm after generation for -14 LUFS broadcast loudness.
"""

import math
import os
import random
import struct
import wave

SR = 48000
TWO_PI = 2.0 * math.pi


def clamp(v: float) -> float:
    return max(-0.98, min(0.98, v))


def write_wav(path: str, left: list[float], right: list[float]) -> None:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    n = min(len(left), len(right))
    buf = bytearray(n * 4)
    for i in range(n):
        lv = int(clamp(left[i]) * 32767.0)
        rv = int(clamp(right[i]) * 32767.0)
        struct.pack_into("<hh", buf, i * 4, lv, rv)
    with wave.open(path, "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(SR)
        wf.writeframes(buf)


def add_sub_drop(left: list[float], right: list[float], t0: float, dur: float = 0.72, amp: float = 0.42, f_start: float = 115.0, f_end: float = 38.0) -> None:
    start = int(t0 * SR)
    length = int(dur * SR)
    phase = 0.0
    for k in range(length):
        idx = start + k
        if idx >= len(left):
            break
        u = k / max(1, length)
        env = (1.0 - math.exp(-k / (0.004 * SR))) * math.exp(-u * 4.2)
        freq = f_end + (f_start - f_end) * math.exp(-u * 9.0)
        phase += TWO_PI * freq / SR
        s = math.sin(phase) * 0.85 + math.sin(phase * 2.0) * 0.15
        left[idx] += s * env * amp
        right[idx] += s * env * amp


def add_kick(left: list[float], right: list[float], t0: float, amp: float = 0.24) -> None:
    add_sub_drop(left, right, t0, dur=0.22, amp=amp, f_start=145.0, f_end=46.0)


def add_rim_tick(left: list[float], right: list[float], t0: float, amp: float = 0.075, pan: float = 0.0, rng: random.Random | None = None) -> None:
    r = rng or random.Random(1)
    start = int(t0 * SR)
    length = int(0.032 * SR)
    gl = amp * (0.5 - 0.35 * pan)
    gr = amp * (0.5 + 0.35 * pan)
    for k in range(length):
        idx = start + k
        if idx >= len(left):
            break
        u = k / SR
        env = math.exp(-u * 140.0)
        body = math.sin(TWO_PI * 1950.0 * u) * 0.55 + math.sin(TWO_PI * 3400.0 * u) * 0.25 + (r.random() * 2.0 - 1.0) * 0.2
        left[idx] += body * env * gl
        right[idx] += body * env * gr


def add_cursor_click(left: list[float], right: list[float], t0: float, amp: float = 0.28) -> None:
    """Crisp tactile macOS-style click transient."""
    start = int(t0 * SR)
    length = int(0.055 * SR)
    for k in range(length):
        idx = start + k
        if idx >= len(left):
            break
        u = k / SR
        # Sharp primary tap + tiny mechanical release 14ms later
        env1 = math.exp(-u * 290.0)
        c1 = (math.sin(TWO_PI * 2400.0 * u) * 0.6 + math.sin(TWO_PI * 4100.0 * u) * 0.4) * env1
        c2 = 0.0
        if u > 0.014:
            u2 = u - 0.014
            c2 = math.sin(TWO_PI * 1650.0 * u2) * math.exp(-u2 * 360.0) * 0.45
        s = (c1 + c2) * amp
        left[idx] += s
        right[idx] += s


def add_chime(left: list[float], right: list[float], t0: float, freq: float = 523.25, dur: float = 0.9, amp: float = 0.14) -> None:
    start = int(t0 * SR)
    length = int(dur * SR)
    for k in range(length):
        idx = start + k
        if idx >= len(left):
            break
        u = k / SR
        env = (1.0 - math.exp(-u / 0.008)) * math.exp(-u * 3.8)
        s = (
            math.sin(TWO_PI * freq * u) * 0.68
            + math.sin(TWO_PI * freq * 2.0 * u) * 0.22 * math.exp(-u * 4.5)
            + math.sin(TWO_PI * freq * 1.5 * u) * 0.10 * math.exp(-u * 5.0)
        )
        left[idx] += s * env * amp * 0.95
        right[idx] += s * env * amp * 1.05


def add_riser(left: list[float], right: list[float], t0: float, dur: float, amp: float = 0.14, seed: int = 42) -> None:
    """Filtered noise + pitch rise leading into key reveals."""
    rng = random.Random(seed)
    start = int(t0 * SR)
    length = int(dur * SR)
    lp_l = 0.0
    lp_r = 0.0
    tone_phase = 0.0
    for k in range(length):
        idx = start + k
        if idx >= len(left):
            break
        u = k / max(1, length)
        env = (u ** 2.2) * (1.0 - math.exp(-(length - k) / (0.015 * SR)))
        # Dynamic one-pole lowpass opening upward
        alpha = 0.015 + 0.34 * (u ** 1.8)
        nl = rng.random() * 2.0 - 1.0
        nr = rng.random() * 2.0 - 1.0
        lp_l += alpha * (nl - lp_l)
        lp_r += alpha * (nr - lp_r)
        # Subtle tonal sweep
        freq = 90.0 + 480.0 * (u ** 2.0)
        tone_phase += TWO_PI * freq / SR
        tone = math.sin(tone_phase) * 0.22
        left[idx] += (lp_l * 0.8 + tone) * env * amp
        right[idx] += (lp_r * 0.8 + tone) * env * amp


def add_pad_chord(left: list[float], right: list[float], t0: float, dur: float, freqs: list[float], amp: float = 0.08, attack: float = 0.35, release: float = 0.7) -> None:
    start = int(t0 * SR)
    length = int(dur * SR)
    for k in range(length):
        idx = start + k
        if idx >= len(left):
            break
        t = k / SR
        atk = min(1.0, t / max(0.001, attack))
        rel = min(1.0, (dur - t) / max(0.001, release))
        env = atk * rel
        sl = 0.0
        sr = 0.0
        for j, f in enumerate(freqs):
            det = 1.0 + (j - len(freqs) / 2.0) * 0.0028
            # Gentle stereo chorus movement
            shimmer = 1.0 + 0.08 * math.sin(TWO_PI * (0.28 + 0.07 * j) * t)
            sl += math.sin(TWO_PI * f * det * t) * shimmer
            sr += math.sin(TWO_PI * f * (2.0 - det) * t) * shimmer
            sl += 0.16 * math.sin(TWO_PI * f * 2.0 * t)
            sr += 0.16 * math.sin(TWO_PI * f * 2.0 * t)
        norm = amp / max(1, len(freqs))
        left[idx] += sl * env * norm
        right[idx] += sr * env * norm


def build_keynote(out_path: str) -> None:
    dur = 26.0
    n = int(dur * SR)
    left = [0.0] * n
    right = [0.0] * n
    rng = random.Random(340400965)

    # 118.8 BPM minimalist Apple-keynote pulse (0.50505 s per beat)
    beat = 60.0 / 118.8

    # Atmospheric low drone from 0.0 to 25.6
    add_pad_chord(left, right, 0.0, 6.2, [55.0, 110.0, 164.81], amp=0.14, attack=0.18, release=0.5)
    add_pad_chord(left, right, 6.2, 4.6, [65.41, 130.81, 196.0, 246.94], amp=0.16, attack=0.2, release=0.45)
    add_pad_chord(left, right, 10.8, 4.0, [73.42, 146.83, 220.0, 261.63], amp=0.17, attack=0.15, release=0.45)
    add_pad_chord(left, right, 14.8, 4.4, [82.41, 164.81, 246.94, 329.63], amp=0.18, attack=0.15, release=0.45)
    # 0.4s stillness before climax (19.2 - 19.6)
    add_pad_chord(left, right, 19.6, 2.9, [55.0, 110.0, 164.81, 220.0], amp=0.19, attack=0.12, release=0.35)
    # Warm iconic finale lockup chord (A add9 / major-tinged warmth)
    add_pad_chord(left, right, 22.5, 3.5, [55.0, 110.0, 164.81, 220.0, 277.18, 329.63], amp=0.26, attack=0.06, release=1.4)

    # Rhythmic pulse bed (kick + rim tick) — pauses during climax silence 19.0–19.6 and finale 22.5+
    t = 2.4
    step = 0
    while t < 22.2:
        if not (19.0 <= t < 19.6):
            if step % 2 == 0:
                add_kick(left, right, t, amp=0.22 if t < 14.8 else 0.25)
            pan = -0.6 if step % 2 == 0 else 0.6
            add_rim_tick(left, right, t + beat * 0.5, amp=0.06, pan=pan, rng=rng)
            if t >= 10.8:
                add_rim_tick(left, right, t + beat * 0.75, amp=0.04, pan=-pan, rng=rng)
        t += beat
        step += 1

    # Filtered noise risers into 2.4s 3D reveal and 22.5s iconic lockup
    add_riser(left, right, 1.15, 1.25, amp=0.18, seed=11)
    add_riser(left, right, 21.05, 1.45, amp=0.22, seed=22)

    # Exact sub-drops on every major keynote cut
    cuts = [
        (0.0, 0.34, 98.0, 38.0),
        (1.1, 0.28, 115.0, 42.0),
        (2.4, 0.46, 130.0, 36.0),
        (6.2, 0.34, 118.0, 40.0),
        (7.8, 0.26, 110.0, 42.0),
        (9.3, 0.26, 110.0, 42.0),
        (10.8, 0.38, 124.0, 38.0),
        (14.8, 0.36, 122.0, 38.0),
        (19.2, 0.22, 90.0, 44.0),   # brief breath impact
        (19.6, 0.34, 128.0, 38.0),  # 10/10 E2E reveal
        (22.5, 0.48, 132.0, 34.0),  # iconic lockup
    ]
    for tc, amp, fs, fe in cuts:
        add_sub_drop(left, right, tc, dur=0.72, amp=amp, f_start=fs, f_end=fe)

    # Crisp glass chimes on key visual reveals
    add_chime(left, right, 2.4, 440.0, dur=1.1, amp=0.11)
    add_chime(left, right, 10.8, 587.33, dur=0.8, amp=0.09)
    add_chime(left, right, 19.6, 659.25, dur=1.0, amp=0.10)
    add_chime(left, right, 22.5, 880.0, dur=1.8, amp=0.12)
    add_chime(left, right, 22.52, 554.37, dur=1.8, amp=0.09)

    # Final smooth fade out 25.1 -> 26.0
    fade_start = int(25.1 * SR)
    fade_len = n - fade_start
    for k in range(fade_len):
        g = max(0.0, 1.0 - (k / max(1, fade_len)))
        left[fade_start + k] *= g
        right[fade_start + k] *= g

    write_wav(out_path, left, right)


def build_demo(out_path: str) -> None:
    dur = 40.0
    n = int(dur * SR)
    left = [0.0] * n
    right = [0.0] * n
    rng = random.Random(20261231)

    # Calm studio ambient pulse bed (warm, unobtrusive behind walkthrough)
    add_pad_chord(left, right, 0.0, 8.0, [65.41, 130.81, 196.0], amp=0.09, attack=0.4, release=0.6)
    add_pad_chord(left, right, 8.0, 8.0, [73.42, 146.83, 220.0], amp=0.09, attack=0.35, release=0.6)
    add_pad_chord(left, right, 16.0, 8.0, [55.0, 110.0, 164.81], amp=0.09, attack=0.35, release=0.6)
    add_pad_chord(left, right, 24.0, 8.0, [61.74, 123.47, 185.0], amp=0.09, attack=0.35, release=0.6)
    add_pad_chord(left, right, 32.0, 8.0, [65.41, 130.81, 196.0, 261.63], amp=0.11, attack=0.35, release=1.4)

    beat = 60.0 / 96.0
    t = 0.0
    step = 0
    while t < 38.5:
        if step % 2 == 0:
            add_kick(left, right, t, amp=0.11)
        add_rim_tick(left, right, t + beat * 0.5, amp=0.032, pan=(-0.5 if step % 2 == 0 else 0.5), rng=rng)
        t += beat
        step += 1

    # Subtle chapter transition chimes at 0, 8, 16, 24, 32s
    chapters = [(0.0, 523.25), (8.0, 587.33), (16.0, 659.25), (24.0, 587.33), (32.0, 783.99)]
    for tc, f in chapters:
        add_chime(left, right, tc, f, dur=0.95, amp=0.11)
        add_sub_drop(left, right, tc, dur=0.45, amp=0.15, f_start=96.0, f_end=42.0)

    # Exact oversized-cursor click SFX synced with video-studio/demo/index.html
    clicks = [
        2.1,   # Ch 1: Brand DNA WCAG palette swatch
        4.6,   # Ch 1: System-1 brand audit badge
        10.2,  # Ch 2: Campaigns Unslop / Generate Brief
        12.9,  # Ch 2: Calibrated Brand Safe badge
        18.1,  # Ch 3: Photoshoot template pick (6 of 43)
        21.2,  # Ch 3: Promo Video mode / export
        26.1,  # Ch 4: Growth SEO/GEO compliance audit
        29.0,  # Ch 4: AG-UI SSE live agent drawer
        33.4,  # Ch 5: Locale switch EN -> VI
        35.4,  # Ch 5: Shift+? Spotlight Tour
        37.6,  # Ch 5: 10/10 E2E Lab -> GAP Native proof
    ]
    for tc in clicks:
        add_cursor_click(left, right, tc, amp=0.30)

    # Gentle fade out 38.8 -> 40.0
    fade_start = int(38.8 * SR)
    fade_len = n - fade_start
    for k in range(fade_len):
        g = max(0.0, 1.0 - (k / max(1, fade_len)))
        left[fade_start + k] *= g
        right[fade_start + k] *= g

    write_wav(out_path, left, right)


if __name__ == "__main__":
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    audio_dir = os.path.join(root, "audio")
    build_keynote(os.path.join(audio_dir, "keynote-score-raw.wav"))
    build_demo(os.path.join(audio_dir, "demo-score-raw.wav"))
    print("Generated keynote-score-raw.wav (26.0s) and demo-score-raw.wav (40.0s)")
