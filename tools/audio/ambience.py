import os, subprocess
import numpy as np

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../crates/idlecore-client/assets/audio/ambience")
SR = 44100
SECS = 8


def band(rng, shape):
    n = SR * SECS
    f = np.fft.rfftfreq(n, 1 / SR)
    spec = np.fft.rfft(rng.standard_normal(n)) * shape(np.maximum(f, 1.0))
    x = np.fft.irfft(spec, n)
    return x / np.abs(x).max()


def bump(f, center, wide):
    return np.exp(-((np.log2(f / center)) ** 2) / (2 * wide**2))


def drops(rng, count):
    n = SR * SECS
    x = np.zeros(n)
    for _ in range(count):
        size, tone = int(SR * rng.uniform(0.008, 0.03)), rng.uniform(900, 3800)
        t = np.arange(size) / SR
        idx = (rng.integers(n) + np.arange(size)) % n
        x[idx] += np.sin(2 * np.pi * tone * (1 + 6 * t) * t) * np.exp(-t * 260) * rng.uniform(0.1, 1.0) ** 2
    return x / np.abs(x).max()


def swell(rng, depth):
    t = np.arange(SR * SECS) / SR
    return 1 + depth * sum(np.sin(2 * np.pi * k * t / SECS + rng.uniform(0, 6.28)) / k for k in (1, 2, 3, 5))


def save(name, x, rms_db):
    x = x * 10 ** (rms_db / 20) / np.sqrt(np.mean(x**2))
    x = np.tanh(x * 1.1) / 1.1
    pcm = (np.clip(x, -0.95, 0.95) * 32767).astype("<i2").tobytes()
    subprocess.run(["oggenc", "-Q", "-r", "-B", "16", "-C", "1", "-R", str(SR), "-q", "2", "-o", f"{OUT}/{name}.ogg", "-"], input=pcm, check=True)
    print(name, os.path.getsize(f"{OUT}/{name}.ogg") // 1024, "KB")


rng = np.random.default_rng(20261224)
rain = band(rng, lambda f: bump(f, 2600, 1.3) / f**0.25) * swell(rng, 0.10) + 0.35 * drops(rng, 520)
save("rain", rain, -25)
fall = (band(rng, lambda f: bump(f, 420, 1.5) / f**0.35) + 0.4 * band(rng, lambda f: bump(f, 2200, 1.0) / f**0.2)) * swell(rng, 0.12)
save("waterfall", fall, -23)
