"""Kısa zar ve sunak sesleri. Üçüncü parti örnek yok; stdlib wave."""

import math
import os
import random
import struct
import wave

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "sfx")
RATE = 22050


def write(name, samples):
    os.makedirs(OUT, exist_ok=True)
    path = os.path.join(OUT, name)
    with wave.open(path, "w") as handle:
        handle.setnchannels(1)
        handle.setsampwidth(2)
        handle.setframerate(RATE)
        frames = bytearray()
        for sample in samples:
            clipped = max(-1.0, min(1.0, sample))
            frames += struct.pack("<h", int(clipped * 32767))
        handle.writeframes(frames)
    print(path, len(samples))


def env(n, attack, release):
    out = []
    for i in range(n):
        a = min(1.0, i / max(1, attack))
        r = min(1.0, (n - 1 - i) / max(1, release))
        out.append(a * r)
    return out


def _clack(out, at, amp, rng, modes, decay, n=None):
    """Sert bir çarpma: kısa gürültü patlaması + rezonans kipleri."""
    n = len(out) if n is None else n
    s0 = int(at * RATE)
    length = int(RATE * 0.12)
    for k in range(length):
        i = s0 + k
        if i >= n:
            break
        t = k / RATE
        burst = rng.uniform(-1, 1) * math.exp(-t * 900)
        ring = sum(a * math.sin(2 * math.pi * f * t) for f, a in modes) * math.exp(-t * decay)
        out[i] += (burst * 0.6 + ring * 0.5) * amp


def roll():
    """Avuçta sallanan iki zar, sonra fırlatılış hışırtısı (≈0,5 sn)."""
    rng = random.Random(6)
    n = int(RATE * 0.55)
    out = [0.0] * n
    bone = ((2350, 1.0), (3720, 0.6), (5110, 0.35))
    iron = ((1830, 0.8), (2990, 0.7), (4470, 0.5), (6150, 0.3))
    t = 0.0
    while t < 0.34:
        modes = bone if rng.random() < 0.5 else iron
        _clack(out, t, rng.uniform(0.25, 0.6), rng, modes, rng.uniform(70, 110))
        t += rng.uniform(0.018, 0.05)
    # bırakış: hava hışırtısı
    lp = 0.0
    for i in range(int(RATE * 0.32), n):
        t = (i - int(RATE * 0.32)) / RATE
        lp += 0.12 * (rng.uniform(-1, 1) - lp)
        out[i] += lp * math.sin(math.pi * min(1.0, t / 0.23)) * 0.9
    peak = max(abs(x) for x in out) or 1
    return [x / peak * 0.8 for x in out]


def land():
    """Zarlar taş masaya düşer: tok vuruş, sekmeler, kısa yuvarlanma, son oturuş."""
    rng = random.Random(9)
    n = int(RATE * 0.9)
    out = [0.0] * n
    bone = ((2100, 1.0), (3350, 0.55), (4900, 0.3))
    iron = ((1650, 0.8), (2720, 0.75), (4100, 0.5), (5800, 0.3))
    # oyuncu zarı (kemik) ve rakip zarı (demir), birbirinden biraz kayık
    for modes, shift, amp in ((bone, 0.0, 1.0), (iron, 0.028, 0.85)):
        t, gap, a = shift, 0.17, amp
        for _ in range(6):
            _clack(out, t, a, rng, modes, 60)
            # taşa çarpan gövdenin tok sesi
            s0 = int(t * RATE)
            for k in range(int(RATE * 0.09)):
                if s0 + k >= n:
                    break
                tt = k / RATE
                out[s0 + k] += math.sin(2 * math.pi * (140 - tt * 500) * tt) * math.exp(-tt * 45) * a * 0.7
            t += gap
            gap *= 0.62
            a *= 0.55
    # kısa yuvarlanma sürtünmesi
    lp = 0.0
    for i in range(int(RATE * 0.05), int(RATE * 0.5)):
        t = i / RATE
        lp += 0.3 * (rng.uniform(-1, 1) - lp)
        out[i] += lp * math.exp(-t * 7) * 0.25
    peak = max(abs(x) for x in out) or 1
    return [x / peak * 0.85 for x in out]


def chime(freqs, seconds):
    n = int(RATE * seconds)
    gain = env(n, int(RATE * 0.01), int(RATE * 0.35))
    samples = [0.0] * n
    for index, freq in enumerate(freqs):
        start = int(index * RATE * 0.11)
        for i in range(start, n):
            t = (i - start) / RATE
            samples[i] += math.sin(2 * math.pi * freq * t) * math.exp(-t * 3.2) * gain[i]
    peak = max(abs(s) for s in samples) or 1
    return [s / peak * 0.65 for s in samples]


def drone():
    """Mahzen uğultusu: alçak kök, tritonla çatışan katman, yavaş vuruş, rüzgâr."""
    rng = random.Random(13)
    n = int(RATE * 8)
    samples = []
    wind = 0.0
    for i in range(n):
        t = i / RATE
        # 8 sn döngüye tam oturan frekanslar (dikiş yok)
        trem = 0.7 + 0.3 * math.sin(2 * math.pi * 0.125 * t)
        body = (
            math.sin(2 * math.pi * 41.25 * t)
            + 0.5 * math.sin(2 * math.pi * 58.375 * t)  # triton: huzursuz
            + 0.3 * math.sin(2 * math.pi * 41.75 * t)  # 0,5 Hz vuruş
            + 0.12 * math.sin(2 * math.pi * 116.75 * t + 0.4)
        )
        wind = 0.995 * wind + 0.005 * rng.uniform(-1, 1)
        gust = 0.5 + 0.5 * math.sin(2 * math.pi * 0.25 * t + 1.0)
        samples.append(body * trem * 0.2 + wind * 6.0 * gust)
    # Döngü dikilmesin diye uçları indir.
    fade = int(RATE * 0.4)
    for i in range(fade):
        g = i / fade
        samples[i] *= g
        samples[-1 - i] *= g
    return samples


NOTE = {"D2": 73.42, "F2": 87.31, "G2": 98.0, "A2": 110.0, "Bb2": 116.54,
        "C3": 130.81, "D3": 146.83, "E3": 164.81, "F3": 174.61, "G3": 196.0, "A3": 220.0,
        "Bb3": 233.08, "C4": 261.63, "C#4": 277.18, "D4": 293.66, "E4": 329.63, "F4": 349.23,
        "G4": 392.0, "A4": 440.0, "Bb4": 466.16, "C#5": 554.37, "D5": 587.33, "E5": 659.25,
        "F5": 698.46, "G#4": 415.30, "A5": 880.0, "Ab4": 415.30, "Eb4": 311.13}


def music():
    """Arka plan müziği, 32 sn kusursuz döngü. Re minör; yavaş, karanlık pad
    akorları, kurgusu bozuk bir müzik kutusu ninnisi ve uzakta bir kilise çanı."""
    rng = random.Random(1666)
    seconds = 32
    n = int(RATE * seconds)
    out = [0.0] * n

    def add(i, x):
        out[i % n] += x

    # 1) pad: her akor 8 sn, yavaş açılıp kapanır, uçları bir sonrakine taşar
    chords = [
        ("D2", "A2", "D3", "F3", "E4"),
        ("Bb2", "F3", "A3", "D4", "E4"),
        ("G2", "D3", "Bb3", "E4", "F4"),
        ("A2", "E3", "G3", "C#4", "Bb4"),  # A7(b9): huzursuz dönüş
    ]
    for c, chord in enumerate(chords):
        s0 = int(c * 8 * RATE)
        length = int(10 * RATE)  # 2 sn sonraki akora taşar (döngüde de)
        for v, name in enumerate(chord):
            for det in (-0.004, 0.0045):
                f = NOTE[name] * (1 + det)
                ph = rng.random()
                lp = 0.0
                cutoff = 0.06 if v == 0 else 0.035
                for k in range(length):
                    t = k / RATE
                    ph += f / RATE
                    saw = (ph % 1.0) * 2 - 1
                    lp += cutoff * (saw - lp)
                    e = min(1.0, t / 2.5) * min(1.0, (10 - t) / 3.0)
                    trem = 0.85 + 0.15 * math.sin(2 * math.pi * 0.25 * t + v)
                    add(s0 + k, lp * e * trem * (0.06 if v == 0 else 0.035))

    # 2) müzik kutusu: seyrek, hafif ayarsız, bant gibi titreyen ninni
    melody = [
        (0.0, "A4"), (0.75, "D5"), (1.5, "F5"), (2.25, "E5"), (3.0, "D5"), (4.5, "C#5"),
        (8.0, "D5"), (8.75, "F5"), (9.5, "E5"), (10.25, "D5"), (11.0, "A4"), (12.5, "Bb4"),
        (16.0, "G4"), (16.75, "Bb4"), (17.5, "D5"), (18.25, "C#5"), (19.0, "Bb4"), (20.5, "A4"),
        (24.0, "E5"), (24.75, "D5"), (25.5, "C#5"), (26.25, "Bb4"), (27.0, "G#4"), (28.5, "A4"),
    ]
    for at, name in melody:
        s0 = int((at + 0.4) * RATE)
        f = NOTE[name] * (1 + rng.uniform(-0.006, 0.006))
        for k in range(int(RATE * 2.2)):
            t = k / RATE
            wob = 1 + 0.004 * math.sin(2 * math.pi * 5.3 * t)
            x = (math.sin(2 * math.pi * f * wob * t)
                 + 0.35 * math.sin(2 * math.pi * f * 2.0 * t) * math.exp(-t * 4)
                 + 0.12 * math.sin(2 * math.pi * f * 4.2 * t) * math.exp(-t * 9))
            add(s0 + k, x * math.exp(-t * 2.1) * min(1.0, t * 400) * 0.1)
        # yankı: mahzen
        for delay, g in ((0.37, 0.35), (0.81, 0.18)):
            d0 = s0 + int(delay * RATE)
            for k in range(int(RATE * 1.6)):
                t = k / RATE
                add(d0 + k, math.sin(2 * math.pi * f * t) * math.exp(-t * 2.6) * 0.1 * g)

    # 3) uzak çan: 16 sn'de bir, uyumsuz kısmi sesler
    for at in (6.0, 22.0):
        s0 = int(at * RATE)
        base = 98.0
        partials = ((0.5, 0.6, 0.9), (1.0, 1.0, 1.4), (1.19, 0.5, 2.0), (1.5, 0.45, 2.4),
                    (2.0, 0.35, 3.1), (2.74, 0.2, 4.5))
        for k in range(int(RATE * 7)):
            t = k / RATE
            x = sum(a * math.sin(2 * math.pi * base * r * t) * math.exp(-t * d) for r, a, d in partials)
            add(s0 + k, x * min(1.0, t * 200) * 0.07)

    # 4) alçak kalp gibi davul: her 4 sn'de çift vuruş, çok kısık
    for beat in range(8):
        for off, a in ((0.0, 1.0), (0.32, 0.6)):
            s0 = int((beat * 4 + 1.0 + off) * RATE)
            for k in range(int(RATE * 0.4)):
                t = k / RATE
                add(s0 + k, math.sin(2 * math.pi * (55 - 40 * t) * t) * math.exp(-t * 9) * a * 0.12)

    peak = max(abs(x) for x in out) or 1
    return [x / peak * 0.75 for x in out]


def heartbeat():
    """Lub-dub, 0,9 sn döngü. Son canda çalar."""
    n = int(RATE * 0.9)
    samples = [0.0] * n
    for start, amp in ((0.0, 1.0), (0.24, 0.7)):
        s0 = int(start * RATE)
        for i in range(s0, min(n, s0 + int(RATE * 0.18))):
            t = (i - s0) / RATE
            f = 52 - t * 90
            samples[i] += math.sin(2 * math.pi * f * t) * math.exp(-t * 26) * amp
    return [s * 0.9 for s in samples]


def whisper():
    """Anlaşılmaz fısıltı: süzgeçli gürültü, hece gibi açılıp kapanan zarf."""
    rng = random.Random(21)
    n = int(RATE * 2.4)
    out = []
    lp = bp = 0.0
    for i in range(n):
        t = i / RATE
        x = rng.uniform(-1, 1)
        lp += 0.35 * (x - lp)
        bp += 0.08 * (lp - bp)
        hiss = lp - bp
        syll = max(0.0, math.sin(2 * math.pi * (3.1 + 1.3 * math.sin(t * 1.7)) * t)) ** 2
        env_ = math.sin(math.pi * t / 2.4)
        out.append(hiss * syll * env_ * 0.9)
    return out


def scare():
    """Ani çığlık: ayrık testere dişleri aşağı süzülür, gürültüyle."""
    rng = random.Random(66)
    n = int(RATE * 1.3)
    out = []
    phases = [0.0, 0.0, 0.0]
    for i in range(n):
        t = i / RATE
        e = min(1.0, t * 40) * math.exp(-t * 2.2)
        s = 0.0
        for k, base in enumerate((620.0, 655.0, 930.0)):
            f = base * (1.0 - 0.45 * t) + 25 * math.sin(2 * math.pi * 7 * t)
            phases[k] += f / RATE
            s += (phases[k] % 1.0) * 2 - 1
        out.append((s * 0.28 + rng.uniform(-1, 1) * 0.35) * e)
    return out


def main():
    write("heartbeat.wav", heartbeat())
    write("whisper.wav", whisper())
    write("scare.wav", scare())
    write("music.wav", music())
    write("land.wav", land())
    write("roll.wav", roll())
    write("win.wav", chime([392, 523.25, 659.25], 0.9))
    write("lose.wav", chime([311, 233, 155], 1.05))
    write("drone.wav", drone())


if __name__ == "__main__":
    main()
