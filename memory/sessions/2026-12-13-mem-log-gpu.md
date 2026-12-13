# 2026-12-13 Memory log: whole-GPU account
## Made
mem log adds gpu_alloc_mb, gpu_reserved_mb, gpu_top from wgpu's allocator report.
## Verified (and how)
Built; mem_log unit test passes; cloud lavapipe run prints the fields (alloc 527, reserved 832 MB).
## Not verified
Values on the PC (Vulkan/DX12 on the 3060 Ti); Mac has none (Metal).
## Next
PC long-play run: compare gpu_reserved_mb and os_private_mb to find the 2 GB gap.
