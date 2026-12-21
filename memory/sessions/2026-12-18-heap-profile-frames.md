# 2026-12-18 heap profile frames

## Made
- orvale_game heap profile uses untrimmed backtraces. The PC run on 8e5ada49 wrote dhat-heap.json (peak 1875 MB) but every allocation site had an empty frame list (`fs: []`), with only 12 frames in the table, all Windows system frames. dhat's trimming found no boundary and dropped everything.

## Findings so far (no names yet)
- Biggest sites at peak: 148, 111, 100, 83, 72, 62, 62, 57, 55 MB. The 100 MB site allocated 4.3 GB in total and a 55 MB one 13.1 GB (churn).

## Not verified
- Builds with --features heap-profile here; the frames on Windows need the PC rerun.
