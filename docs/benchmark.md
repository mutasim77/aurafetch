# Reproducing the local macOS startup measurement

Build with `cargo build --release --locked`. Run from the repository root:

```sh
python3 - <<'PY'
import statistics, subprocess, time
for label, args, count in [('default', [], 20), ('details', ['--details'], 8)]:
    samples = []
    for _ in range(count):
        start = time.perf_counter()
        subprocess.run(['./target/release/aurafetch', *args], stdout=subprocess.DEVNULL, check=True)
        samples.append((time.perf_counter() - start) * 1000)
    print(label, 'median ms:', statistics.median(samples), 'range ms:', min(samples), max(samples))
PY
```

On 7 December 2026, an Apple M1 with macOS 26.7.3 measured **61.29 ms median** for 20 default invocations (60.63–76.16 ms range) and **439.17 ms median** for eight `--details` invocations (403.19–496.17 ms range). The release binary was 1,327,872 bytes. These are process startup and collection times with stdout discarded. Fastfetch and Neofetch were not installed, so no comparison is claimed. Results vary with hardware, filesystem cache, and power state.
