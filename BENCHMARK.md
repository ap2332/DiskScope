# SpaceSniffer vs. standard scan vs. MFT scan

**On the same Windows x64 PC, the MFT scan took 2.15 seconds for drive `C:\`, compared with 23.33 seconds for a standard scan.** That makes the MFT scan about **10.8× faster** in these runs.

| Scanner | Full drive · `C:\` | Test folder · 25,601 files | Access used |
| :--- | ---: | ---: | :--- |
| SpaceSniffer 2.1.0.21 | Did not finish | 5.828 s · includes saving | Standard |
| RustSizeSniffer 1.0.0 · standard | 23.33 s | 0.137 s · JSON output | Standard |
| RustSizeSniffer 1.0.0 · MFT | **2.15 s** | Whole drives only | Administrator |

> [!NOTE]
> Compare times within each column. The full-drive figures use RustSizeSniffer’s internal scan timer. The folder figures include startup and output. SpaceSniffer encountered `List index out of bounds (14)` during the full-drive test and was stopped. There is no valid full-drive speed ratio against SpaceSniffer.

## Which mode will I get?

- **Standard** works for folders and whole drives without administrator access. It also runs automatically if the MFT cannot be read.
- **MFT** requires a whole NTFS drive and permission to read the volume. Look for **NTFS MFT** in the status bar or `"mft": true` in the JSON output. The app does not request elevation.

<details>
<summary>Full-drive measurements and commands</summary>

| Run | Time | Files | Directories | Skipped | Read errors |
| --- | ---: | ---: | ---: | ---: | ---: |
| Standard 1 | 22.436 s | 959,533 | 180,860 | 130 | 337 |
| Standard 2 | 24.227 s | 959,529 | 180,860 | 130 | 337 |
| MFT | 2.151 s | 964,291 | 185,018 | 530 | 0 |

The MFT scan read the NTFS file index directly instead of opening each directory in turn. The standard result is the mean of two runs. The MFT result comes from one previously recorded administrator run. The ratio is 23.3315 ÷ 2.151 ≈ 10.8. Different access rights and file changes affect the counts.

Run each program separately. For SpaceSniffer, record launch-to-exit time only if the scan completes automatically without errors. For RustSizeSniffer, check the `mft` and `ms` fields.

```powershell
Measure-Command { Start-Process .\SpaceSniffer.exe -ArgumentList 'scan C:\ autoclose' -Wait }
.\RustSizeSniffer-1.0.0.exe --scan C:\ | ConvertFrom-Json
```

</details>

## Why does the README mention 40×?

That figure compares **two folder workflows**. SpaceSniffer saved a snapshot. RustSizeSniffer printed a JSON summary. MFT only works on whole volumes, so it did not participate in this test.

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
