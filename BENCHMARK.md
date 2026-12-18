# Windows disk space analysis benchmark

**Test date** 2026-12-15 · **Platform** Windows 11 Home x64 build 26300

**Hardware** Intel Core i7-11370H · 8 logical processors · 15.7 GiB OS-visible RAM · 512 GB NVMe SSD

**Volume** C: · NTFS · 510,476,488,704 bytes · 4,096 bytes per cluster

RustSizeSniffer 1.1.5 completed a full drive scan in **6.429 s** with standard permissions and **2.392 s** with administrator access to the NTFS Master File Table (MFT). These medians differ by **4.037 s**. The elevated scans saw more files and reported fewer read errors.

> [!IMPORTANT]
> The tools scanned a live system drive at different times. The eDirStat build added files between the RustSizeSniffer and eDirStat trials. The small difference between their standard medians is within the spread of each application's runs. These observations do not establish a general speed ranking.

[Standard scans](#standard-scans) · [MFT scans](#mft-scans) · [Folder comparison](#folder-comparison) · [Method](#method) · [Historical results](#historical-results) · [Download observations (CSV)](benchmark-results.csv)

## Standard scans

Full C: drive, normal Windows session. Each row lists three observations in execution order. Times are seconds.

| Application | Timer | Run 1 | Run 2 | Run 3 | Median |
| --- | --- | ---: | ---: | ---: | ---: |
| RustSizeSniffer 1.1.5 | Internal, 8 workers | 7.476 | 6.052 | 6.429 | **6.429** |
| eDirStat 2.2.0 | Internal, directory walker | 9.555 | 6.511 | 5.711 | **6.511** |

RustSizeSniffer reported `mft: false` and counted 971,475–971,479 files. Each scan reported 181,422 directories, 130 skipped entries and 337 read errors. eDirStat reported 995,500–995,512 files and 186,438 directories. Its report did not include a read-error count.

### Launch to JSON response

A separate test alternated the two applications, starting with RustSizeSniffer. Each stopwatch ran from command invocation until PowerShell received the full JSON text. Parsing and validation followed the timer. Both tools ran without elevation.

| Application | Run 1 | Run 2 | Run 3 | Median | Reported files |
| --- | ---: | ---: | ---: | ---: | ---: |
| RustSizeSniffer 1.1.5 | 5.981 s | 6.081 s | 5.699 s | **5.981 s** | 990,253–990,279 |
| SquirrelDisk 2.6.1 | 4.490 s | 4.498 s | 5.258 s | **4.498 s** | 990,308–990,337 |

SquirrelDisk returned a limited summary sooner in this test. Its backend was not verified. RustSizeSniffer reported standard mode, 337 read errors and internal times of 5.781, 5.910 and 5.545 s. The drive had changed since the first series. Do not subtract times across series to estimate startup cost. An earlier attempt with overlapping processes and broken output pipes was discarded.

### TreeSize Free 4.8.1.610

TreeSize ran with `/NOADMIN`. The clock started at launch. A status strip was sampled every 250 ms plus capture time. We recorded when the final status first appeared and required it to remain stable for 3.5 seconds with the stop control inactive. The confirmation interval is excluded.

| Trial | First final status | Files | Errors | Disposition |
| --- | ---: | ---: | ---: | --- |
| 1 | 16.709 s | 990,456 | 337 | Confirmed |
| 2 | 13.641 s | 990,463 | 337 | Excluded. Access prompt observed, completion check timed out |
| 3 | 14.885 s | 990,494 | 337 | Confirmed |

The two confirmed readings are GUI observations. We do not report a three-run median for this series. The status bar can settle before the window finishes drawing.

## MFT scans

Full C: drive, elevated. Internal times in seconds. Only runs with a positive indication that the MFT path succeeded qualify here. Administrator permissions alone do not establish which scanner ran.

| Application | Evidence | Run 1 | Run 2 | Run 3 | Median |
| --- | --- | ---: | ---: | ---: | ---: |
| RustSizeSniffer 1.1.5 | `mft: true` × 3 | 2.755 | 2.392 | 2.326 | **2.392** |
| eDirStat 2.2.0 | MFT success marker × 3 | 6.926 | 3.558 | 3.025 | **3.558** |

RustSizeSniffer counted 976,374–976,375 files and 185,588 directories, skipped 532 entries and reported zero read errors. Its standard and MFT runs used the same executable. The ratio of its standard to MFT median times was **2.69**. eDirStat reported 998,348–998,350 files and 190,701 directories in MFT mode. Its standard to MFT ratio was **1.83**. Changes in access, coverage and cache state prevent attributing the entire difference to the scanning algorithm.

## Elevated scans with CSV export

| Application | Run 1 | Run 2 | Run 3 | Median | Files in root summary |
| --- | ---: | ---: | ---: | ---: | ---: |
| WizTree 4.34 x64 | 6.153 s | 5.170 s | 6.611 s | **6.153 s** | 1,001,901–1,001,903 |
| WinDirStat 2.9.3 x64 | 8.642 s | 7.262 s | 7.206 s | **7.262 s** | 1,001,903–1,001,905 |

These are elevated C: runs from launch through process exit. All six returned exit code 0 and produced a root summary. WizTree wrote about 205 MB per run and WinDirStat about 242 MB. The stopwatch includes report generation and disk writes. Neither output confirmed the backend for these runs, so both are listed separately. Temporary reports were removed after recording their aggregate counts.

## Folder comparison

The fixed test tree contained **25,601 files** in **257 directories** including the root, totaling **1,292,804 logical bytes**. This workload stresses enumeration of many tiny files. Whole-volume MFT timings are excluded.

### Internal scan time

| Application | Run 1 | Run 2 | Run 3 | Median |
| --- | ---: | ---: | ---: | ---: |
| RustSizeSniffer 1.1.5 | 20 ms | 31 ms | 15 ms | **20 ms** |
| eDirStat 2.2.0 | 41.066 ms | 12.910 ms | 14.647 ms | **14.647 ms** |

### Time to a usable result

All times below are milliseconds from launch. Read each result together with the last column. A short JSON summary, a complete CSV, an interactive window and a saved snapshot require different amounts of work.

| Application | Run 1 | Run 2 | Run 3 | Median | Endpoint |
| --- | ---: | ---: | ---: | ---: | --- |
| RustSizeSniffer 1.1.5 | 146 | 147 | 128 | **146** | JSON summary and exit |
| SquirrelDisk 2.6.1 | 321 | 363 | 299 | **321** | Fresh JSON, top one, and exit |
| eDirStat 2.2.0 | 345 | 170 | 188 | **188** | Benchmark report and exit |
| WizTree 4.34 x64 | 1,289 | 994 | 1,230 | **1,230** | CSV export |
| WinDirStat 2.9.3 x64 | 2,370 | 2,159 | 2,772 | **2,370** | CSV export |
| TreeSize Free 4.8.1.610 | 2,327 | 1,943 | 2,039 | **2,039** | Status bar displayed 25,601 files |
| SpaceSniffer 2.1.0.21 | 4,728 | 4,403 | 3,656 | **4,403** | Save snapshot and exit |

**Output checks.** eDirStat reported 25,602 files, one more than the fixture count, while matching the logical byte total. The reason for the count difference was not verified. RustSizeSniffer, WinDirStat and WizTree agreed on the file count and logical size. RustSizeSniffer skipped the junction and reported no errors. SquirrelDisk returned 25,601 files but reported zero bytes in its size field. TreeSize displayed 1.2 MB of data and zero allocated bytes. WizTree also reported zero allocated bytes. SpaceSniffer wrote three 2,003,608-byte snapshots. Equal snapshot lengths alone do not establish identical contents.

## Method

- **Sampling.** Three trials per row unless otherwise specified. The median is the middle value after sorting. All samples are shown because three runs cannot establish a stable performance distribution.
- **Order.** RustSizeSniffer MFT ran first, followed by standard scans and SquirrelDisk. The folder trials followed a pilot run and repeated the order RustSizeSniffer, SquirrelDisk, WizTree, WinDirStat, SpaceSniffer. TreeSize and eDirStat ran separately.
- **Timing.** PowerShell used a monotonic stopwatch for external measurements. For the folder CSV tests the harness waited for launcher exit, then polled every 20 ms for an exclusively readable file over 1 MB. Root totals were checked separately. TreeSize used a 60 ms polling delay plus capture time to match the file count against a reference image. Its result measures the appearance of the count, which may precede the final redraw.
- **Permissions.** Folder programs were launched from a standard session. WinDirStat can relaunch with higher privileges. Child process privileges were not verified for every trial. TreeSize used `/NOADMIN`.
- **Limitations.** The system drive was live. No reboot, cache flush or background workload control was applied. Compiler downloads were active during parts of the session. Output and build files were on the same volume. File sizes, links, exclusions and access errors can affect coverage. These results describe one PC and workload.

### Reading the data

The [CSV](benchmark-results.csv) contains aggregate observations. A blank cell means the metric was unavailable or inapplicable. Only compare values within the same scope and timer. `standard-launch` identifies the launching session. `unverified` indicates that the scanner did not report its backend. Trial numbers restart for each workload. Times are in milliseconds. No file lists or user paths are included.

### Reproduction

Use a new test directory with 256 subdirectories named `d0` through `d255`. In each, create 100 files named `項目0.dat` through `項目99.dat` with sizes 1 through 100 bytes respectively. Add a four-byte file named `&name.txt` and a directory junction to an external test folder containing one 2,000-byte file at the root. For a full-drive export, replace the test path with the drive root and run the CSV commands from an elevated session. Keep folder reports outside the tree and use a unique report path for each run.

```powershell
# Repeat in a normal session and an elevated session. Check the reported backend.
.\RustSizeSniffer-1.1.5.exe --scan C:\ 8 | ConvertFrom-Json
.\edirstat.exe C:\ --benchmark
.\SquirrelDisk.com scan C:\ --fresh --json -n 1

# Example folder operations
.\RustSizeSniffer-1.1.5.exe --scan C:\TestTree 8 | ConvertFrom-Json
.\edirstat.exe C:\TestTree --benchmark
.\SquirrelDisk.com scan C:\TestTree --fresh --json -n 1
.\WizTree64.exe C:\TestTree /export=C:\Results\wiz-1.csv /silent=1 /exportfiles=1 /exportfolders=1
.\WinDirStat.exe C:\TestTree /saveto C:\Results\wds-1.csv
.\TreeSizeFree.exe /NOADMIN C:\TestTree
.\SpaceSniffer.exe scan C:\TestTree save C:\Results\space-1.sns autoclose
```

### eDirStat build

Built from the supplied eDirStat 2.2.0 source archive with Rust nightly 2026-07-15 (`da80ed070`, Windows x64 GNU). We kept the locked dependencies and enabled the default features. To reduce build time we disabled link-time optimization and used 16 codegen units. Results apply to this local build.

The benchmark command reports timing and counts. To distinguish automatic fallback from a successful MFT scan, we added two diagnostic lines in `crates/edirstat/src/engine/traversal.rs`. They write to standard error within the timed region. Only the selected branch emits a marker. We made no changes to traversal or counting.

```diff
- // Raw scan was executed successfully, end thread execution
+ eprintln!("BENCH_BACKEND=mft");
  return;
...
- // Setup global injector for starting and overflow tasks
+ eprintln!("BENCH_BACKEND=standard");
  let injector = Arc::new(Injector::new());
```

```powershell
$env:CARGO_PROFILE_RELEASE_LTO = "off"
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = "16"
cargo +nightly-2026-07-15-x86_64-pc-windows-gnu build --release --locked
```

## Historical results

The earlier SpaceSniffer full-drive test ended with **List index out of bounds (6)**. The last observation without an error was 230.481 s after the first observed scan title. The error appeared by 230.597 s. Completion time is unknown, so this run is excluded from performance rankings.

| Earlier version | Mode | Internal times (s) | Median (s) |
| --- | --- | --- | ---: |
| RustSizeSniffer 1.0.0 | Standard | 7.335, 5.235, 5.234 | 5.235 |
| RustSizeSniffer 1.0.0 | MFT | 2.151 | 2.151 |
| RustSizeSniffer 1.0.1 | Standard | 6.096, 5.264, 5.260 | 5.264 |

The **100×** reference in earlier documentation came from dividing the lower bound on time to error by a single 1.0.0 MFT scan (230.481 / 2.151 ≈ 107.15). It cannot establish a completed-scan speedup. Earlier isolated-session measurements of 23.33 s and 21.809 s were excluded. See the [archived test notes](https://github.com/ap2332/RustSizeSniffer/blob/971287d/BENCHMARK.md) for the original timing intervals and six-run folder test.

## MFT optimization follow-up · 2026-12-19

The 1.1.7 candidate finished faster in all seven pairs. Median scan time fell by **434 ms (21.4%)** on this PC.

| Build | 1 | 2 | 3 | 4 | 5 | 6 | 7 | Median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1.1.6 (ms) | 3740 | 2005 | 2105 | 2030 | 2022 | 2031 | 1978 | **2030** |
| Candidate (ms) | 1626 | 1603 | 1596 | 1608 | 1570 | 1562 | 1576 | **1596** |

Each pair used the same live NTFS system volume and elevated CLI command (`--scan C:\ 8`). The older build ran first in odd pairs and second in even pairs. Times are reported by the scanner and include the slower first run. All 14 scans confirmed MFT mode, reported zero read errors and skipped 524 entries. File counts varied from 1,038,451 to 1,038,529 as the volume changed. These results apply to this workload.

In a separate seven-pair test, the experimental standard scanner took 5,684 ms at the median versus 5,640 ms for 1.1.6. We kept the original standard scanner for 1.1.7.
