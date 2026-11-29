<p align="center">
  <a href="https://www.rust-lang.org/"><img alt="Rust 1.82 or newer" src="https://img.shields.io/badge/Rust-1.82%2B-CE422B?style=flat-square&logo=rust&logoColor=white"></a>
  <a href="https://www.python.org/downloads/"><img alt="Python 3.11 or newer" src="https://img.shields.io/badge/Python-3.11%2B-3776AB?style=flat-square&logo=python&logoColor=white"></a>
  <a href="https://opensource.org/licenses/MIT"><img alt="MIT licence" src="https://img.shields.io/badge/Licence-MIT-75590C?style=flat-square"></a>
</p>

<p align="center">
  <sub><b>Figures</b> — drawn by a Python renderer, pinned exactly</sub><br>
  <a href="https://github.com/reflex-dev/xy"><img alt="xy 0.0.6" src="https://img.shields.io/badge/xy-0.0.6-4B8BBE?style=flat-square&labelColor=2B2F36"></a>
  <a href="https://numpy.org/"><img alt="numpy 1.24 or newer" src="https://img.shields.io/badge/numpy-%E2%89%A51.24-4DABCF?style=flat-square&labelColor=2B2F36&logo=numpy&logoColor=white"></a>
</p>

<p align="center">
  <sub><b>Analyses, I/O and interface</b> — from crates.io, at the versions <code>Cargo.lock</code> resolves</sub><br>
  <a href="https://crates.io/crates/egui"><img alt="egui 0.35" src="https://img.shields.io/badge/egui-0.35-6D747C?style=flat-square&labelColor=2B2F36"></a>
  <a href="https://crates.io/crates/eframe"><img alt="eframe 0.35" src="https://img.shields.io/badge/eframe-0.35-6D747C?style=flat-square&labelColor=2B2F36"></a>
  <a href="https://crates.io/crates/arrow-array"><img alt="arrow-array 56.2" src="https://img.shields.io/badge/arrow--array-56.2-6D747C?style=flat-square&labelColor=2B2F36"></a>
  <a href="https://crates.io/crates/parquet"><img alt="parquet 56.2" src="https://img.shields.io/badge/parquet-56.2-6D747C?style=flat-square&labelColor=2B2F36"></a>
  <a href="https://crates.io/crates/rayon"><img alt="rayon 1.12" src="https://img.shields.io/badge/rayon-1.12-6D747C?style=flat-square&labelColor=2B2F36"></a>
  <a href="https://crates.io/crates/ndarray"><img alt="ndarray 0.16" src="https://img.shields.io/badge/ndarray-0.16-6D747C?style=flat-square&labelColor=2B2F36"></a>
  <a href="https://crates.io/crates/kiddo"><img alt="kiddo 5.3" src="https://img.shields.io/badge/kiddo-5.3-6D747C?style=flat-square&labelColor=2B2F36"></a>
  <a href="https://crates.io/crates/delaunator"><img alt="delaunator 1.1" src="https://img.shields.io/badge/delaunator-1.1-6D747C?style=flat-square&labelColor=2B2F36"></a>
  <a href="https://crates.io/crates/clap"><img alt="clap 4.6" src="https://img.shields.io/badge/clap-4.6-6D747C?style=flat-square&labelColor=2B2F36"></a>
  <a href="https://crates.io/crates/serde"><img alt="serde 1.0" src="https://img.shields.io/badge/serde-1.0-6D747C?style=flat-square&labelColor=2B2F36"></a>
  <a href="https://crates.io/crates/proptest"><img alt="proptest 1.11" src="https://img.shields.io/badge/proptest-1.11-6D747C?style=flat-square&labelColor=2B2F36"></a>
</p>

<h1 align="center">MOSNA Enhanced — MOSNA and Tysserand reimplemented in Rust</h1>

Spatial network construction and analysis for spatial omics: a native
application that reconstructs a spatial network per sample, measures which cell
types sit next to which, and groups neighbourhoods into spatial niches.

## Architecture

MOSNA Enhanced reimplements in Rust the algorithms of two Python tools from
PancaldiLAB, [Tysserand](https://github.com/PancaldiLab/tysserand) and
[MOSNA](https://github.com/PancaldiLab/MOSNA), and runs them as one native
program, with no Python scientific stack:

| Step | Algorithms from | Rust |
|---|---|---|
| 1 — spatial networks (Delaunay, kNN, edge trimming) | Tysserand | `mosna-core::geometry` |
| 2 — assortativity (mixing matrices, permutation null, z-scores) | MOSNA | `mosna-core::assortativity` |
| 3 — niches (neighbourhood aggregation, UMAP, GMM / Leiden / spectral) | MOSNA | `mosna-core::{nas, reduction, clustering, niches}` |

Around this scientific core, `mosna-pipeline` runs the three steps,
`mosna-config` and `mosna-io` read the configuration and the tables, and
`mosna-cli` and `mosna-gui` are the command line and the interface. Python is
only used to draw the figures: `mosna-xy` describes each one, and the `xy`
renderer in `python/` draws it.

## Install

| | Windows | Linux (and macOS) |
|---|---|---|
| installer | `INSTALLATION.exe`, double-clicked | `./install.sh`, in a terminal |
| prerequisites | none, it installs what is missing | Rust 1.82+, a C compiler, Python 3.11+ |
| installed into | `%LOCALAPPDATA%\Programs\MOSNA` | `~/.local` (or `--prefix`) |
| first install | 20 to 40 minutes | a few minutes |

From a checkout, both build MOSNA from the sources; from a
[release](https://github.com/OwenGriere/MOSNA_Enhanced/releases), both use the
binaries it carries and compile nothing. Either way they hand over to the same
installer, `mosna-install`, so the result is the same on both: the `mosna` and
`mosna-gui` binaries, the starting configuration, the icon, a desktop shortcut
and an application menu entry, and — unless the figures are left out — a
Python environment of its own for the figure renderer. Nothing is written into
the Python you work in.

Each installer then deletes the other's: once installed, `INSTALLATION.exe`
removes `install.sh` and `install.sh` removes `INSTALLATION.exe` and
`UNINSTALL.exe`, so an
installed folder only keeps the files for its own system.

### Windows — `INSTALLATION.exe`

1. Download the repository: **Code → Download ZIP**, then right-click the ZIP
   → **Extract all**. `INSTALLATION.exe` does not work from inside the ZIP: it
   has to sit in the extracted folder, next to `Cargo.toml`.
2. Open the extracted folder and double-click **`INSTALLATION.exe`**.
3. A window asks for:
   * **the folder to put MOSNA in** — by default `MOSNA_Enhanced` in your
     user folder (`C:\Users\<you>\MOSNA_Enhanced`), since `Downloads` is no
     place to keep it. A folder picked with **Parcourir…** receives a
     `MOSNA_Enhanced` folder inside it; it must be empty, new, or an earlier
     copy of MOSNA;
   * **a desktop shortcut** — ticked by default; the Start Menu entry is
     written either way;
   * **the figures module** (Python, about 85 MB) — ticked by default.
4. Click **Installer**. The window then:
   1. moves the folder to the chosen place (the downloaded copy is removed);
   2. installs what is missing, each only if it is not already there: the
      **Microsoft C++ build tools** (several GB, the longest step — Windows
      asks once for administrator rights), **Rust**, and **Python 3.12** when
      the figures are wanted. It uses `winget` and falls back to the official
      installers;
   3. compiles MOSNA (10 to 20 minutes the first time);
   4. installs it into `%LOCALAPPDATA%\Programs\MOSNA`, with the shortcuts;
   5. deletes `install.sh`.
5. At the end, **Lancer MOSNA** opens the interface. Afterwards, start it from
   the desktop shortcut or the Start Menu.

The quicker way is a
[release](https://github.com/OwenGriere/MOSNA_Enhanced/releases): download
`mosna-windows-x86_64.zip`, extract it, and double-click the
**`INSTALLATION.exe`** inside. It finds the binaries already built beside it,
so steps 4.2 and 4.3 shrink to Python alone, when the figures are wanted and
it is missing: no C++ build tools, no Rust, no compilation — a few minutes.

Leave the window open until it says so: it cannot be closed while installing.
Everything it prints is also kept in `%TEMP%\mosna-install.log`, which is the
file to look at, or to send, when something fails.

**To update**, download and extract the new version and run its
`INSTALLATION.exe`, choosing the folder MOSNA is already in. The window
recognises the earlier copy and offers **Mettre à jour et installer**: your
results and your configuration are kept, only MOSNA's own files are replaced.
What is already installed (build tools, Rust, Python) is not reinstalled, and
the build reuses the previous one, so an update is much faster.

**To uninstall**, double-click **`UNINSTALL.exe`** in MOSNA's folder. It
always removes MOSNA, its shortcuts and its figures environment, and the build
(`target\`, several GB); your configuration is kept. It also offers to remove:

* **the C++ build tools, Rust and Python 3.12**, each one found on the machine.
  Those `INSTALLATION.exe` installed itself are ticked: it writes them down in
  `.mosna-prerequisites`, at the root of the folder. The others are left
  unticked, since other software may use them. Removing the build tools asks
  for administrator rights, and leaves the Visual Studio Installer itself, to
  be removed from Settings → Apps if nothing else needs it.
* **the MOSNA folder itself**, unticked: it holds whatever you put there,
  results included.

Its log is kept in `%TEMP%\mosna-uninstall.log`. To remove MOSNA alone from a
terminal instead:

```bat
target\release\mosna-install.exe --uninstall
```

The command line is installed but not added to the `PATH`; from a terminal, use
`%LOCALAPPDATA%\Programs\MOSNA\bin\mosna.exe`.

If the window does not open at all, the message that appears is almost always
about the graphics driver (no OpenGL 2): update it, then run
`INSTALLATION.exe` again.

### Linux — `install.sh`

What it needs, to build:

* the **Rust toolchain**, 1.82 or newer — `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
* a **C compiler**, and **Python 3.11 or newer** for the figures:

  | | |
  |---|---|
  | Debian, Ubuntu, Mint | `sudo apt install build-essential python3 python3-venv` |
  | Fedora, RHEL | `sudo dnf install gcc python3` |
  | Arch, Manjaro | `sudo pacman -S base-devel python` |
  | openSUSE | `sudo zypper install gcc python3` |

`install.sh` checks for all of this before it starts building, and names the
command to run if something is missing — Python is only asked for when the
figures are wanted.

```bash
git clone https://github.com/OwenGriere/MOSNA_Enhanced.git
cd MOSNA_Enhanced
./install.sh                     # into ~/.local, with a desktop launcher
```

| option | |
|---|---|
| `--no-figures` | smallest install: no Python environment |
| `--prefix /usr/local` | somewhere else, here for everyone (needs write access) |
| `--no-desktop-shortcut` | no launcher on the desktop; the menu entry is still written |
| `--dry-run` | show what would be done, without touching the disk |
| `--uninstall` | remove it again — with the same `--prefix`, if one was given |

It builds `mosna`, `mosna-gui` and `mosna-install` with `cargo build
--release`, then installs:

| | |
|---|---|
| `~/.local/bin/mosna`, `~/.local/bin/mosna-gui` | the command line and the interface |
| `~/.local/share/mosna/` | the starting configuration, and the figures' environment, `venv/` |
| `~/.local/share/applications/`, the desktop | the launchers, with the icon |

and, once the install has succeeded, deletes `INSTALLATION.exe` and
`UNINSTALL.exe` (not on
`--dry-run`, `--uninstall` or `--help`). If `~/.local/bin` is not on your
`PATH`, which some distributions do not do, the installer says so and gives
the full path to the interface.

Run next to already-built binaries — the `mosna-linux-x86_64.tar.gz` of a
[release](https://github.com/OwenGriere/MOSNA_Enhanced/releases), unpacked —
the same script compiles nothing and needs no Rust nor C compiler.

The graphical interface needs a running desktop session — X11 or Wayland,
either is fine; on a headless machine the `mosna` command line still works in
full. `MOSNA_PYTHON` overrides the interpreter used for the figures, which is
what to set when working from a checkout against an environment of your own.

### How much it weighs

| | size | needed for |
|---|---:|---|
| `mosna` and `mosna-gui` | 38 MB | everything |
| Python environment (`xy`, numpy) | ~85 MB | the figures only |

The analyses are Rust and depend on no scientific stack; the **figures** are
drawn by [`xy`](https://github.com/reflex-dev/xy), a Python charting library,
which is the only reason Python is needed. `--no-figures` (or unticking the
figures module on Windows) skips the second row: the analyses then run exactly
as before and write all of their tables; only the images are left undrawn, and
each run says so instead of failing. Installing the renderer later draws the
figures the next run produces.

The full instructions are also in the manual, inside the interface:
**Viewer → Documentation → Installation**.

## Use

```bash
mosna-gui                        # the interface
mosna --help                     # the command line, for scripts and clusters
```

Every figure is written as a **PNG**, which is what the interface's gallery
shows. No figure is written as HTML: the only HTML file MOSNA produces is the
report, and only when **Generate report** is clicked.

**Generate report** gathers all of them into `report.html` at the root of the
working directory. One tab per analysis; inside each, the cohort's figures
first and then a patient at a time; a search box that filters by patient,
sample or file name; and thumbnails that open full size. A fourth tab lists everything else in the
directory. It references the figures rather than copying them, so a report of
five hundred figures is six hundred kilobytes and travels with the folder.

The command line runs the same steps the interface's buttons do:

```bash
mosna tysserand-network --file CONFIG/configuration.yaml --working_dir /data/run
mosna assortativity     --file CONFIG/configuration.yaml --working_dir /data/run
mosna niche-analysis    --file CONFIG/configuration.yaml --working_dir /data/run
mosna generate-report                                    --working_dir /data/run
mosna clear-temporary                                    --working_dir /data/run
```

The last two take no configuration: they act on a directory that already
exists, which is what lets them be run on results copied off a cluster.

The three analyses, and `sensitivity-analysis` over its whole grid, end with
their computing time, stage by stage — the algorithms alone, without checking,
reading or writing files, nor drawing figures — which is what a benchmark
compares. The interface shows the same numbers under each analysis in its
Queue tab.

Add `--benchmark` to any command to also get those times as a CSV in
`<working_dir>/benchmark/<command>_<date>.csv`: one row per patient/sample
(one per network), one column per stage in seconds, plus each sample's total
with its I/O. A last `cohort` row holds the stages run once over the whole
cohort and the whole command's wall-clock time; an empty cell is a stage not
computed for that row (read from the cache, for instance).

`--working_dir` only receives results. `Nodes directory` and a custom
`Network directory` are read where the configuration says; a relative one is
taken relative to the configuration file, not to the working directory.

```text
Compute time — the algorithms alone, without checking, reading or writing files, nor drawing figures; summed over the samples where they run in parallel:
  Delaunay triangulation               0.029 s
  Reconnection of isolated cells       0.022 s
  total                                0.052 s
```

A sensitivity analysis is prepared in the interface and can be run from either
place. **Write the plan (log)**, on the sensitivity screen, writes
`Niche_Analysis/sensitivity_analysis/sensitivity_plan.log`: it explains every
run the grid will make, in order, with what each recomputes and what the whole
grid costs, and it holds the configuration the runs start from. The same file
then runs the analysis, with a progress bar for the grid and one for the run
in progress:

```bash
mosna sensitivity-analysis --log sensitivity_plan.log --plan-only   # read it
mosna sensitivity-analysis --log sensitivity_plan.log               # run it
mosna sensitivity-analysis --log sensitivity_plan.log --working_dir /scratch/run
```

### UMAP implementation — `umap_mode`

When a niche sub-section (`Aggregated nodes` or `Per sample`) asks for
`reducer_type: umap`, the key `umap_mode` chooses which implementation of UMAP
is reproduced. Each starts its layout the way that implementation does, so
there is no longer a separate `init` key; one left in an older configuration is
ignored, and dropped when the interface saves it.

| `umap_mode` | What runs | Its own defaults |
|---|---|---|
| `umap-learn` *(default)* | Python's umap-learn 0.5.12, as `mosna/clustering.py` calls it, on the aggregated features themselves: exact neighbours below 4096 cells and NN-descent above, the spectral start (eigenvectors of the normalised Laplacian, components of a disconnected graph placed as umap-learn places them), scaled to a largest coordinate of 10 with noise σ = 10⁻⁴ and each axis rescaled to `[0, 10]`. | `n_neighbors: 15`, `metric: euclidean`, `min_dist: 0.1` |
| `seurat` | R Seurat's chain. First `ScaleData`: each feature centred, divided by its standard deviation, clipped at 10 from above. Then `RunPCA`: the first `n_pcs` components, at most 50 and at most the number of features minus one. Then `RunUMAP` through uwot: neighbours by Annoy (50 trees, `search_k = 2 · n_neighbors · 50`), exact below 4096 cells for `euclidean`; uwot's smooth-kNN and fuzzy union; the spectral start scaled to 10 with noise σ = 10⁻⁴, or uwot's scaled PCA when the graph is disconnected; uwot's single-threaded gradient descent; the result centred. | `n_neighbors: 30`, `metric: cosine`, `min_dist: 0.3`, `n_pcs: 30` |

Choosing a mode in the interface fills `n_neighbors`, `metric` and `min_dist`
with that implementation's defaults. They stay editable afterwards. `n_pcs` is
only editable in the `seurat` mode.

```yaml
Niche Analysis:
  Aggregated nodes:
    reducer_type: umap
    n_neighbors: 30
    metric: cosine
    min_dist: 0.3
    umap_mode: seurat   # or umap-learn
    n_pcs: 30           # seurat only
```

Both keys are optional: a configuration without them runs with `umap-learn`.
They are ignored with `reducer_type: none`, and greyed out in the interface
then.

The reduction directory ends in `_mode-umap-learn` or `_mode-seurat_npcs-<n>`,
and the register records the mode. No run made before the key existed is
therefore taken for a run of either mode: those started from a PCA layout.
`umap_mode` and `n_pcs` can be swept over in a sensitivity analysis like
`metric`. Both modes are seeded, so either gives the same embedding twice.

The Seurat mode departs from R in one place: its random streams are this
port's own, `irlba`'s start vector among them, so its principal components
agree with R's to `irlba`'s tolerance (1e-5) rather than to the bit, with
their signs fixed (largest loading positive). The PCA is a port of `irlba`
working from matrix-vector products alone: neither the scaled matrix nor a
features × features one is stored, so a NAS table of a whole transcriptome —
two statistics per gene, tens of thousands of columns — goes through. On 16
cores, 20 000 cells × 40 000 columns took about 30 seconds.

Its gradient descent is sequential, as uwot's is by default, so it is the
slower mode: on 200 000 cells it took about four minutes, against under one
for umap-learn. `CPU: max` runs that descent on every core too, as uwot does
with `n_sgd_threads > 1` — faster, but the embedding then changes from run to
run; any number of threads leaves it sequential and reproducible.

`n_neighbors` counts the cell itself, as in umap-learn: `n_neighbors: 20` links
each cell to its 19 nearest other cells.

### Niche clustering — `clusterer_type: gmm`

`gmm` fits a Gaussian mixture of `n_clusters` components by
expectation-maximisation, and each cell takes the niche of its most likely
component. It reproduces the Python reference's
`torchgmm.bayes.GaussianMixture(n_clusters)`, with torchgmm 0.1.4's settings:

| Setting | Value |
|---|---|
| Covariance | **diagonal**: one variance per component and per feature, no correlation between features (torchgmm's `covariance_type="diag"`) |
| Start | k-means centres, then covariances from the k-means groups |
| Stop | mean log-likelihood moving by less than `1e-3`, or 100 iterations |
| Regularisation | `1e-6` added to every variance |

A diagonal component is an axis-aligned ellipse: a niche stretched along a
diagonal of the embedding is covered by several components rather than one.
That is the model the Python reference fits, so the niches are comparable with
it. Earlier versions of MOSNA_Enhanced fitted full covariances (scikit-learn's
default) instead; runs cached by them are computed again, under the same run
numbers.

Two departures from torchgmm, both deliberate: the fit is seeded, so a run
gives the same niches twice; and a component whose variance collapses to zero
gets more regularisation instead of stopping the run with an error.

## Benchmark

*To come.*
