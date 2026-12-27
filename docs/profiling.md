# Profiling

> **Note:** Hosted Nsight Compute (NCU) profiling on Modal (`T4`, `L4`, `L4x4`, `A100`, `H100`, `B200`) is currently disabled in KernelBot.

## Non-Modal runners (`--mode profile`)

Leaderboards backed by non-Modal runners support `--mode profile`:

- **AMD ROCm (`rocPROF`)**: e.g. `MI300`, `MI355X`
- **GitHub NVIDIA (`NCU`)**: e.g. `B200_Nebius`, `NVIDIA`

```bash
popcorn submit submission.py \
  --leaderboard YOUR_LEADERBOARD \
  --gpu B200_Nebius \
  --mode profile \
  --no-tui
```

The task evaluator must implement `profile` mode (and for NVIDIA NCU, launch the submitted kernel inside an NVTX push/pop range named `custom_kernel`). Problem authors can follow the reference-kernels [NCU integration guide](https://github.com/gpu-mode/reference-kernels/blob/main/docs/ncu-profiling.md).

## Explicit Brev profiling (`--profile-brev`)

If you have access to a Brev NCU profiler endpoint, use `--profile-brev` to submit directly to that service and download `ncu-details.txt`, `ncu-details.csv`, and `profile.ncu-rep` artifacts locally.

### 1. Install and register

```bash
curl -fsSL https://raw.githubusercontent.com/gpu-mode/popcorn-cli/main/install.sh | bash
popcorn register discord
export POPCORN_BREV_PROFILER_URL=https://http--brev-profiler-proxy--dxfjds728w5v.code.run
```

`BREV_PROFILER_URL` is also accepted. Brev profiling uses that service's deployed `reference-kernels` checkout.

### 2. Profile a benchmark shape

`--benchmark-index N` profiles `benchmarks[N]`; omitting `--benchmark-index` profiles every benchmark entry for that leaderboard.

QR v2 (`batch: 20; n: 32; cond: 1; seed: 43214`):

```bash
curl -O https://raw.githubusercontent.com/gpu-mode/reference-kernels/main/problems/linalg/qr_v2/submission.py
popcorn submit submission.py --leaderboard qr_v2 --profile-brev --benchmark-index 0 --no-tui
```

Eigh (dense `n=512` row):

```bash
curl -O https://raw.githubusercontent.com/gpu-mode/reference-kernels/main/problems/linalg/eigh_py/submission.py
popcorn submit submission.py --leaderboard eigh --profile-brev --benchmark-index 3 --no-tui
```

Cholesky (`batch=4096, n=32`):

```bash
curl -O https://raw.githubusercontent.com/gpu-mode/reference-kernels/main/problems/linalg/cholesky_py/submission.py
popcorn submit submission.py --leaderboard cholesky --profile-brev --benchmark-index 0 --no-tui
```

To target late or specific kernels on a Brev profiler that advertises request capture options:

```bash
popcorn submit submission.py --leaderboard cholesky --profile-brev --benchmark-index 0 \
  --ncu-kernel-name 'regex:my_kernel' --ncu-kernel-name-base demangled \
  --ncu-launch-count 2
```

### Eigh benchmark index table (`reference-kernels`)

| Index | Shape |
| ---: | --- |
| 0 | `batch: 20; n: 32; cond: 1; seed: 43214` |
| 1 | `batch: 40; n: 176; cond: 1; seed: 423011` |
| 2 | `batch: 40; n: 352; cond: 1; seed: 123456` |
| 3 | `batch: 640; n: 512; cond: 2; seed: 1029` |
| 4 | `batch: 60; n: 1024; cond: 2; seed: 75342` |
| 5 | `batch: 8; n: 2048; cond: 1; seed: 224466` |
| 6 | `batch: 640; n: 512; cond: 2; seed: 770001; case: mixed` |
| 7 | `batch: 60; n: 1024; cond: 2; seed: 770002; case: mixed` |
| 8 | `batch: 640; n: 512; cond: 0; seed: 770003; case: rankdef` |
| 9 | `batch: 640; n: 512; cond: 0; seed: 770004; case: clustered` |
| 10 | `batch: 60; n: 1024; cond: 0; seed: 770005; case: nearrank` |
| 11 | `batch: 640; n: 512; cond: 0; seed: 780001; case: lapack_dense_even_spectrum` |
| 12 | `batch: 60; n: 1024; cond: 0; seed: 780007; case: lapack_dense_geometric_spectrum` |

### 3. Read the artifacts

Downloaded reports extract `ncu-details.txt`, `ncu-details.csv`, and the optional `profile.ncu-rep` GUI report. Open the GUI report on macOS with:

```bash
open -a "NVIDIA Nsight Compute" '<path/to/profile.ncu-rep>'
```

## Normal submit commands

```bash
popcorn submit submission.py --leaderboard qr_v2 --gpu B200 --mode test --no-tui
popcorn submit submission.py --leaderboard qr_v2 --gpu B200 --mode benchmark --no-tui
popcorn submit submission.py --leaderboard qr_v2 --gpu B200 --mode leaderboard --no-tui
```
