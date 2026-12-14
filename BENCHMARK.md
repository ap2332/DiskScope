# Scan timing and scope

On a synthetic Windows x64 folder tree, the RustSizeSniffer 1.0.0 command-line scan finished in **137 ms** at the median. The recorded SpaceSniffer 2.1.0.21 scan-and-save workflow took **5,827.5 ms** at the median. The ratio is 42.5×, rounded to about 40×.

## What was timed

The folder contained 25,601 files in 257 directories including the root, with 1,292,804 logical bytes. RustSizeSniffer skipped one entry and reported no read errors.

| Workflow | Six elapsed times in ms | Median in ms |
| --- | --- | ---: |
| SpaceSniffer scan, save snapshot, close | 5844, 6342, 5935, 5774, 5811, 5434 | 5827.5 |
| RustSizeSniffer 1.0.0 scan, read JSON, exit | 135, 130, 139, 139, 139, 123 | 137 |
| RustSizeSniffer internal scanner only | 42, 41, 43, 43, 42, 40 | 42 |

The SpaceSniffer results come from an earlier run on the same fixture. Each run wrote a 2,003,608-byte snapshot. The RustSizeSniffer release was retested separately with eight workers and JSON output. The first two rows include process startup. The internal timer in the last row is excluded from the comparison.

These workflows have different output costs. The ratio does not isolate scanner speed, measure MFT performance, or predict a particular drive’s results. Caching, permissions, background activity and the mix of file sizes can all affect timing.

## Repeat on a test folder

Use the same absolute folder path for both programs, save each snapshot outside that folder under a fresh name, and measure elapsed time from launch to exit. Run each command six times.

```powershell
.\RustSizeSniffer-1.0.0.exe --scan "C:\TestTree" 8 | ConvertFrom-Json
Start-Process .\SpaceSniffer.exe -ArgumentList 'scan "C:\TestTree" save "C:\Results\run-1.sns" autoclose' -Wait
```

## NTFS fast path

Only a full drive scan with read access to the NTFS volume can use the Master File Table. The scanner reads metadata in 2 MB batches. It counts logical sizes by file name, including hard links, skips reparse points and excludes alternate data streams. A live scan is not a snapshot. Files can change during the scan.

The status bar displays **NTFS MFT** on success. The JSON field `mft` is true for that path. Folder scans and unsupported or inaccessible volumes use parallel directory traversal. The app does not request elevation.

The optional integration test reads the [ntfs testfs1 fixture](https://github.com/ColinFinck/ntfs/tree/master/testdata) without mounting it. Set `NTFS_TEST_IMAGE` to the local testfs1 path and run `cargo test --locked --release --lib mkntfs_image -- --ignored`. It checks a fragmented MFT, resident and non-resident data, a sparse file and 512 subdirectories.
