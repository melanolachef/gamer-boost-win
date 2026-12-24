# Feasibility Measurements

Phase 1 tested the riskiest architectural assumptions. These are results from **one machine**, not general claims.

**Machine:** Ryzen 5 5500, Radeon RX 5500 XT (driver 32.0.21030.2001), 16 GB RAM, Windows 11 build 26300,
standard user token. **Date:** December 2026.

| Question | Result | Conclusion |
|---|---|---|
| Can GPU temperature be read without a vendor SDK or elevation? | Yes, through `D3DKMTQueryAdapterInfo` | Use it first. Other vendors still need testing, and the value was not cross-checked with another tool. |
| Can PresentMon 2.6.1 run without elevation? | No: "access denied", exit code 6, for a user outside *Performance Log Users* | Frame-time capture needs opt-in permission |
| Does closing the window free the WebView? | Yes, see below | A separate background process is not needed |
| Is polling the process list affordable? | Yes, see below | List often; open only processes that are new |

## Application footprint

Release build. Sums cover the application and all its child processes.

| State | Processes | Private memory | Working set |
|---|---|---|---|
| Window open | 7 | 148.1 MB | 344.2 MB |
| Window closed | 1 | 5.5 MB | 35.2 MB |

With the window closed, the process used no measurable CPU time over 15 seconds. This build does no background
work yet, so the number must be measured again once detection exists. Working set sums count shared pages more
than once.

## Process scan

`gbw bench-scan`, release build, 200 iterations, 217 processes, of which 100 could be opened.

| Operation | Median | 95th percentile | Maximum |
|---|---|---|---|
| List only | 5.95 ms | 9.61 ms | 14.69 ms |
| List and open every process | 11.69 ms | 16.65 ms | 21.71 ms |

## Not tested yet

- PresentMon with *Performance Log Users* membership
- NVIDIA and Intel GPUs, laptops, hybrid CPUs and Windows 10
- Behavior alongside games protected by anti-cheat software
