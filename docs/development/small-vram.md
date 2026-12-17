# Local 6 GB RTX playtests

The upstream minimum is 8 GB VRAM. The opt-in `profiles/rtx-6gb-quality.ini`
is an experimental starting point, not a guarantee that a 6 GB card can run
every scene. It leaves shared launcher defaults and shader replacements alone.

The profile uses Series S at 1920x1080 with DLSS Quality and preset K. Draw
distance and the title's post effects remain unchanged. Streamed textures are
one level coarser, crowds and traffic are 85%, and frame generation, Ray
Reconstruction, Neural Rendering and Frame Warp are off to reduce allocation
pressure. Original hardware ray tracing remains enabled. These are visible
tradeoffs; compare matched images and motion before selecting final settings.

From the repository root in PowerShell:

```powershell
. ./scripts/workspace-env.ps1
./scripts/build-local.ps1
./scripts/get-runtimes.ps1 -Destination ./target/release -Components D3D12,DLSS,SDL3
./scripts/run-6gb.ps1 -GameDirectory '<game directory>' -Mode Bind
./scripts/run-6gb.ps1 -GameDirectory '<game directory>' -Mode Prepare
./scripts/run-6gb.ps1 -GameDirectory '<game directory>' -Mode Play
```

`build-local.ps1` requires committed source and builds with release Fat LTO,
one codegen unit and `target-cpu=native`. That executable is for the build PC;
use `build-release.ps1` for portable releases. Build tools must already be
installed. Compiler jobs are capped at four for memory headroom on 16 GB PCs.

The scripts place their downloads, temporary files, logs, shader cache and
title data in the checkout. No driver-profile installation is requested. The
workspace environment explicitly sets `LARP_WORKSPACE_DATA=1`: the runtime
then permits only this compiled checkout's ignored `.cache`, `cache`, `data`
and `logs` roots. Source directories and nested source trees remain refused;
without the opt-in, the entire source tree remains refused as before. This
also lets synthetic cache tests use the local temporary directory.
The game directory supplies the input files. Profile settings and saves live under
`data/rtx-6gb-quality`; existing settings there are preserved. F10 edits this
local copy. The run script clears inherited `LARP_*` overrides in its process
before applying the profile. Preparation uses the same settings as play.

The spill mover refactor avoids allocating a candidate vector when promotion
headroom is zero, while still pruning expired/ineligible weak references and
reporting the real candidate count in diagnostics. It changes neither texture
pressure thresholds nor promotion ordering with available headroom. Its two
regression tests cover pruning, reference lifetimes, candidate identity/order
and a later recovery frame. `scripts/performance/spill-scan.rs` provides a
standalone synthetic CPU comparison; its allocation and timing results do not
establish a gameplay FPS improvement.

Follow [the performance procedure](performance.md) for capture-free scored
runs, p50/p95/p99 frame times and separate visual checks. Validate warm shader
reuse and positive frame progress before calling a build playable. Report
untested scenes and hardware explicitly. A rebuild may invalidate the startup
manifest; existing translation and driver caches should not be deleted.
