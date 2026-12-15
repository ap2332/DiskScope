# SpaceSniffer vs. standard scan vs. MFT scan

**SpaceSniffer showed an error after about 230.6 seconds.** The wait for the error was **at least 43×** the median time RustSizeSniffer 1.0.1 took to complete a standard scan (5.264 seconds). Both ran on the same Windows x64 PC with standard permissions.

| Scanner | Full drive · `C:\` | Test folder · 25,601 files | Access used |
| :--- | ---: | ---: | :--- |
| SpaceSniffer 2.1.0.21 | ~230.6 s to error | 5.828 s · includes saving | Standard |
| RustSizeSniffer 1.0.1 · standard | **5.264 s** | — | Standard |
| RustSizeSniffer 1.0.0 · standard | 5.235 s | 0.137 s · JSON output | Standard |
| RustSizeSniffer 1.0.0 · MFT | **2.151 s** | Whole drives only | Administrator |

> [!NOTE]
> SpaceSniffer did not complete the full-drive scan. The 43× figure compares time to error with time to completion. It cannot establish how quickly SpaceSniffer would finish. The MFT and folder measurements came from earlier tests.

## How we calculated 43×

SpaceSniffer ran first on the live C: drive without saving a snapshot. RustSizeSniffer then ran three times. All three runs reported `"mft": false`, 959,746 files, 181,085 directories, 130 skipped entries and 337 read errors. A completed scan can still have unreadable entries.

| Timing | SpaceSniffer 2.1.0.21 | RustSizeSniffer 1.0.1 · standard |
| --- | ---: | ---: |
| Scan start to error or completion | ≥230.481 s to error | 6.096, 5.264, 5.260 s |
| Launch to error or JSON result | ≥231.002 s to error | 6.431, 5.393, 5.407 s |

**230.481 ÷ 5.264 = 43.78**, rounded down to **43×**. Including startup and JSON processing gives a separate comparison of at least **42×** (231.002 ÷ 5.407). Both figures use the median RustSizeSniffer time. File changes, cache state and background activity can affect results.

<details>
<summary>How the error was timed</summary>

We checked the SpaceSniffer window title and error dialog roughly every 100 ms. The title first showed `full scan` at 0.521 s after launch. The last check without the dialog began at 231.002 s. The next check detected `List index out of bounds (6)` at 231.118 s. We used the earlier check to avoid counting any time spent waiting for the dialog to close.

The lower bound is 231.002 − 0.521 = **230.481 s**. An earlier run showed `List index out of bounds (14)`, but its error onset was not recorded. Its exit time is excluded.

</details>

## Which mode will I get?

- **Standard** works for folders and whole drives without administrator access. It also runs automatically if the MFT cannot be read.
- **MFT** requires a whole NTFS drive and permission to read the volume. Look for **NTFS MFT** in the status bar or `"mft": true` in the JSON output. The app does not request elevation.

<details>
<summary>Earlier 1.0.0 full-drive test · standard vs. MFT</summary>

| Run | Time | Files | Directories | Skipped | Read errors |
| --- | ---: | ---: | ---: | ---: | ---: |
| Standard 1 | 7.335 s | 959,207 | 180,888 | 130 | 337 |
| Standard 2 | 5.235 s | 959,207 | 180,888 | 130 | 337 |
| Standard 3 | 5.234 s | 959,207 | 180,888 | 130 | 337 |
| MFT | 2.151 s | 964,291 | 185,018 | 530 | 0 |

The standard result is the median of three runs in a normal Windows session. All three reported `"mft": false`. The single administrator run reported `"mft": true`. The difference was 5.235 − 2.151 = **3.084 seconds** (about 2.43× as fast). Permissions and files changed between runs, so the counts differ. These are measurements of version 1.0.0.

**Correction:** The earlier 23.33-second figure came from an isolated test environment. A repeat inside that environment took 21.809 seconds. Those runs are excluded from the comparison because they do not represent normal Windows use.

Run each program separately. For the newer timing comparison, substitute the 1.0.1 executable. If SpaceSniffer fails, record the error time separately and exclude the time waiting for dismissal. For RustSizeSniffer, check the `mft` and `ms` fields.

```powershell
Start-Process .\SpaceSniffer.exe -ArgumentList 'scan C:\ autoclose' -PassThru
.\RustSizeSniffer-1.0.0.exe --scan C:\ | ConvertFrom-Json
```

</details>

## Earlier folder test · scan and save vs. JSON output

The earlier **42.5×** result (5,827.5 ÷ 137) compares two folder workflows. SpaceSniffer saved a snapshot. RustSizeSniffer printed a JSON summary. MFT only works on whole volumes, so it did not participate in this test.

<details>
<summary>Folder timings and reproduction steps</summary>

The folder contained 25,601 files in 257 directories including the root, with 1,292,804 logical bytes. RustSizeSniffer skipped one entry and reported no read errors.

| Workflow | Six elapsed times in ms | Median in ms |
| --- | --- | ---: |
| SpaceSniffer scan, save snapshot, close | 5844, 6342, 5935, 5774, 5811, 5434 | 5827.5 |
| RustSizeSniffer 1.0.0 scan, read JSON, exit | 135, 130, 139, 139, 139, 123 | 137 |
| RustSizeSniffer internal scanner only | 42, 41, 43, 43, 42, 40 | 42 |

The SpaceSniffer results come from an earlier run on the same fixture. Each run wrote a 2,003,608-byte snapshot. The RustSizeSniffer release was retested separately with eight workers and JSON output. The first two rows include process startup. The internal timer in the last row is excluded from the comparison.

These workflows have different output costs. The ratio does not isolate scanner speed, measure MFT performance, or predict a particular drive’s results. Caching, permissions, background activity and the mix of file sizes can all affect timing.

**Repeat on a test folder**

Use the same absolute folder path for both programs, save each snapshot outside that folder under a fresh name, and measure elapsed time from launch to exit. Run each command six times.

```powershell
.\RustSizeSniffer-1.0.0.exe --scan "C:\TestTree" 8 | ConvertFrom-Json
Start-Process .\SpaceSniffer.exe -ArgumentList 'scan "C:\TestTree" save "C:\Results\run-1.sns" autoclose' -Wait
```

</details>

<details>
<summary>NTFS implementation and test fixture</summary>

Only a full drive scan with read access to the NTFS volume can use the Master File Table. The scanner reads metadata in 2 MB batches. It counts logical sizes by file name, including hard links, skips reparse points and excludes alternate data streams. A live scan is not a snapshot. Files can change during the scan.

The optional integration test reads the [ntfs testfs1 fixture](https://github.com/ColinFinck/ntfs/tree/master/testdata) without mounting it. Set `NTFS_TEST_IMAGE` to the local testfs1 path and run `cargo test --locked --release --lib mkntfs_image -- --ignored`. It checks a fragmented MFT, resident and non-resident data, a sparse file and 512 subdirectories.

</details>
