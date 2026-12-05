# Terminal benchmark

Scrollback 10000 lines, window [1000, 700], vsync off: False. The run took 23m 46s, finishing 2026-12-05 16:32 EST.

| Terminal | Version |
| --- | --- |
| waftty | waftty 0.10.2 |
| waftty quick | waftty 0.10.2 |
| xfce4-terminal | xfce4-terminal 1.1.3 (Xfce 4.18) |
| guake | Guake Terminal: 3.10 |
| alacritty | alacritty 0.13.2 |
| kitty | kitty 0.32.2 created by Kovid Goyal |
| ghostty | Ghostty 1.4.1-main+93967b7f9 |
| wezterm | wezterm 20240203-110809-5046fc22 |
| rio | rioterm 0.5.29 |

## Memory

![Memory](ram.png)

The cursor-rested figures read the same memory again 13 seconds after the output, once a terminal that stops blinking its cursor has; what goes only then is held all the while the cursor blinks.

PSS shares each library page among the processes that map it; USS is the terminal's own. X server pixmaps and GPU memory are held elsewhere on the terminal's behalf.

| Terminal | Idle PSS | Idle USS | Heavy PSS | Heavy USS | Idle, cursor rested | Heavy, cursor rested | X server pixmaps | GPU |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| waftty | 25.6 MiB | 24.1 MiB | 32.6 MiB | 31.1 MiB | 25.6 MiB | 32.6 MiB | 0.0 MiB | 0 MiB |
| waftty quick | 26.8 MiB | 25.3 MiB | 33.9 MiB | 32.4 MiB | 26.8 MiB | 33.9 MiB | 0.0 MiB | 0 MiB |
| xfce4-terminal | 12.4 MiB | 8.1 MiB | 23.0 MiB | 18.6 MiB | 12.4 MiB | 23.0 MiB | 0.1 MiB | 0 MiB |
| guake | 42.7 MiB | 35.0 MiB | 49.5 MiB | 41.7 MiB | 42.7 MiB | 49.5 MiB | 0.0 MiB | 0 MiB |
| alacritty | 51.3 MiB | 35.8 MiB | 69.8 MiB | 54.2 MiB | 51.3 MiB | 69.8 MiB | 0.0 MiB | 9 MiB |
| kitty | 65.4 MiB | 46.0 MiB | 91.0 MiB | 71.7 MiB | 67.4 MiB | 91.0 MiB | 0.0 MiB | 3 MiB |
| ghostty | 144.3 MiB | 107.9 MiB | 147.8 MiB | 111.4 MiB | 142.3 MiB | 147.8 MiB | 1.0 MiB | 44 MiB |
| wezterm | 102.1 MiB | 69.2 MiB | 131.8 MiB | 98.9 MiB | 105.9 MiB | 135.6 MiB | 0.0 MiB | 3 MiB |
| rio | 114.3 MiB | 81.9 MiB | 135.0 MiB | 102.6 MiB | 114.3 MiB | 135.0 MiB | 0.0 MiB | 14 MiB |

### Where the memory comes from

![Memory under load by source](ram-sources.png)

Each figure is the PSS of the terminal's own processes after 40 MiB of output. Left out are the shell and test commands, and the session bus a run starts for a single-instance terminal with the desktop services on it (the portal, and for xfce4-terminal xfconfd and gvfsd), which a desktop already runs. Private data is heap and other anonymous memory, scrollback included; code and libraries are mapped from files, each shared page divided among the processes that map it; X server pixmaps and GPU memory are held outside the terminal on its behalf and are not in its PSS.

| Terminal | Processes counted (MiB) | Left out (MiB) |
| --- | --- | --- |
| waftty | waftty 32.6 | sleep 0.1 |
| waftty quick | waftty 33.9 | sleep 0.1 |
| xfce4-terminal | xfce4-terminal 23.0 | sleep 0.1 |
| guake | guake 49.5 | sh 0.2, sleep 0.1 |
| alacritty | alacritty 69.8 | sleep 0.1 |
| kitty | kitty 91.0 | sleep 0.1 |
| ghostty | ghostty 147.8 | sleep 0.1 |
| wezterm | wezterm-gui 131.8 | sleep 0.1 |
| rio | rio 135.0 | sleep 0.1 |

| Terminal | Private data (heap, scrollback) | Code and libraries | Shared memory | X server pixmaps | GPU memory | Total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| waftty | 12.1 MiB | 19.2 MiB | 1.3 MiB | 0.0 MiB | 0.0 MiB | 32.6 MiB |
| waftty quick | 12.2 MiB | 20.4 MiB | 1.3 MiB | 0.0 MiB | 0.0 MiB | 33.9 MiB |
| xfce4-terminal | 17.4 MiB | 5.6 MiB | 0.1 MiB | 0.1 MiB | 0.0 MiB | 23.1 MiB |
| guake | 34.4 MiB | 15.1 MiB | 0.0 MiB | 0.0 MiB | 0.0 MiB | 49.5 MiB |
| alacritty | 35.1 MiB | 34.6 MiB | 0.0 MiB | 0.0 MiB | 9.0 MiB | 78.8 MiB |
| kitty | 58.8 MiB | 32.2 MiB | 0.0 MiB | 0.0 MiB | 3.0 MiB | 94.0 MiB |
| ghostty | 60.5 MiB | 86.3 MiB | 1.0 MiB | 1.0 MiB | 44.0 MiB | 192.8 MiB |
| wezterm | 57.8 MiB | 74.0 MiB | 0.0 MiB | 0.0 MiB | 3.0 MiB | 134.8 MiB |
| rio | 50.4 MiB | 84.6 MiB | 0.0 MiB | 0.0 MiB | 14.0 MiB | 149.0 MiB |

## Throughput

![Throughput](throughput.png)

## Smoothness under load

![Smoothness](smoothness.png)

| Terminal | Frames/s | Median gap | p99 gap | Longest gap | Echo median | Echo p95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| waftty | 112 | 9 ms | 12 ms | 13 ms | 9.1 ms | 13.9 ms |
| waftty quick | 113 | 9 ms | 11 ms | 13 ms | 8.4 ms | 11.4 ms |
| xfce4-terminal | 10 | 104 ms | 126 ms | 126 ms | 56.7 ms | 143.7 ms |
| guake | 10 | 100 ms | 126 ms | 126 ms | 137.6 ms | 185.2 ms |
| alacritty | 120 | 8 ms | 9 ms | 9 ms | 7.2 ms | 11.2 ms |
| kitty | 96 | 8 ms | 17 ms | 17 ms | 17.9 ms | 25.7 ms |
| ghostty | 60 | 17 ms | 17 ms | 17 ms | 16.5 ms | 23.6 ms |
| wezterm | 59 | 17 ms | 25 ms | 26 ms | 46.4 ms | 59.8 ms |
| rio | 120 | 8 ms | 9 ms | 9 ms | 18.1 ms | 22.2 ms |

## CPU

![CPU](cpu.png)

| Terminal | Idle | One line every 16 ms | While 40 MiB print | CPU time for 40 MiB |
| --- | ---: | ---: | ---: | ---: |
| waftty | 0.00% | 9.4% | 137% | 0.30 s |
| waftty quick | 0.00% | 9.1% | 146% | 0.27 s |
| xfce4-terminal | 0.00% | 2.7% | 81% | 0.31 s |
| guake | 0.00% | 4.3% | 84% | 0.32 s |
| alacritty | 0.00% | 1.7% | 103% | 0.30 s |
| kitty | 0.01% | 1.1% | 95% | 0.54 s |
| ghostty | 0.22% | 5.6% | 197% | 0.60 s |
| wezterm | 0.00% | 3.2% | 122% | 1.12 s |
| rio | 0.25% | 1.9% | 96% | 0.31 s |

## Latency and startup

![Latency](latency.png)

![Startup](startup.png)

| Terminal | Plain | SGR | Unicode | Latency median | Latency p95 | Startup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| waftty | 151 MB/s | 234 MB/s | 178 MB/s | 0.6 ms | 0.9 ms | 43 ms |
| waftty quick | 221 MB/s | 240 MB/s | 185 MB/s | 0.6 ms | 0.8 ms | 43 ms |
| xfce4-terminal | 96 MB/s | 131 MB/s | 69 MB/s | 0.7 ms | 0.9 ms | 64 ms |
| guake | 116 MB/s | 129 MB/s | 64 MB/s | 0.5 ms | 0.8 ms | 174 ms |
| alacritty | 124 MB/s | 145 MB/s | 118 MB/s | 1.3 ms | 1.6 ms | 80 ms |
| kitty | 63 MB/s | 108 MB/s | 61 MB/s | 8.2 ms | 11.7 ms | 380 ms |
| ghostty | 162 MB/s | 147 MB/s | 155 MB/s | 19.5 ms | 27.9 ms | 319 ms |
| wezterm | 35 MB/s | 66 MB/s | 38 MB/s | 20.7 ms | 25.0 ms | 116 ms |
| rio | 213 MB/s | 215 MB/s | 133 MB/s | 10.5 ms | 14.8 ms | 169 ms |
