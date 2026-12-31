# Terminal benchmark

Scrollback 10000 lines, window [1000, 700], vsync off: False. The run took 23m 48s, finishing 2026-12-08 02:34 EST.

| Terminal | Version |
| --- | --- |
| waftty | waftty 0.10.3 |
| waftty quick | waftty 0.10.3 |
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
| waftty | 30.4 MiB | 28.9 MiB | 37.8 MiB | 36.3 MiB | 30.4 MiB | 37.8 MiB | 0.0 MiB | 0 MiB |
| waftty quick | 30.4 MiB | 28.9 MiB | 37.9 MiB | 36.4 MiB | 30.4 MiB | 37.9 MiB | 0.0 MiB | 0 MiB |
| xfce4-terminal | 13.5 MiB | 10.2 MiB | 25.4 MiB | 22.1 MiB | 13.5 MiB | 25.4 MiB | 0.1 MiB | 0 MiB |
| guake | 44.9 MiB | 39.8 MiB | 57.3 MiB | 52.2 MiB | 44.9 MiB | 57.3 MiB | 0.0 MiB | 0 MiB |
| alacritty | 58.8 MiB | 56.4 MiB | 77.4 MiB | 75.0 MiB | 58.8 MiB | 77.4 MiB | 0.0 MiB | 9 MiB |
| kitty | 74.3 MiB | 71.2 MiB | 99.6 MiB | 96.5 MiB | 76.3 MiB | 99.6 MiB | 0.0 MiB | 3 MiB |
| ghostty | 171.8 MiB | 165.9 MiB | 172.9 MiB | 167.0 MiB | 169.8 MiB | 172.9 MiB | 1.0 MiB | 43 MiB |
| wezterm | 126.7 MiB | 122.5 MiB | 155.8 MiB | 151.6 MiB | 129.6 MiB | 158.6 MiB | 0.0 MiB | 3 MiB |
| rio | 134.0 MiB | 130.4 MiB | 154.9 MiB | 151.3 MiB | 134.0 MiB | 154.9 MiB | 0.0 MiB | 14 MiB |

### Where the memory comes from

![Memory under load by source](ram-sources.png)

Each figure is the PSS of the terminal's own processes after 40 MiB of output. Left out are the shell and test commands, and the session bus a run starts for a single-instance terminal with the desktop services on it (the portal, and for xfce4-terminal xfconfd and gvfsd), which a desktop already runs. Private data is heap and other anonymous memory, scrollback included; code and libraries are mapped from files, each shared page divided among the processes that map it; X server pixmaps and GPU memory are held outside the terminal on its behalf and are not in its PSS.

| Terminal | Processes counted (MiB) | Left out (MiB) |
| --- | --- | --- |
| waftty | waftty 37.8 | sleep 0.1 |
| waftty quick | waftty 37.9 | sleep 0.1 |
| xfce4-terminal | xfce4-terminal 25.4 | sleep 0.1 |
| guake | guake 57.3 | sh 0.2, sleep 0.1 |
| alacritty | alacritty 77.4 | sleep 0.1 |
| kitty | kitty 99.6 | sleep 0.1 |
| ghostty | ghostty 172.9 | sleep 0.1 |
| wezterm | wezterm-gui 155.8 | sleep 0.1 |
| rio | rio 154.9 | sleep 0.1 |

| Terminal | Private data (heap, scrollback) | Code and libraries | Shared memory | X server pixmaps | GPU memory | Total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| waftty | 12.8 MiB | 23.7 MiB | 1.3 MiB | 0.0 MiB | 0.0 MiB | 37.8 MiB |
| waftty quick | 12.5 MiB | 24.0 MiB | 1.3 MiB | 0.0 MiB | 0.0 MiB | 37.9 MiB |
| xfce4-terminal | 18.9 MiB | 6.4 MiB | 0.1 MiB | 0.1 MiB | 0.0 MiB | 25.5 MiB |
| guake | 40.2 MiB | 17.1 MiB | 0.0 MiB | 0.0 MiB | 0.0 MiB | 57.3 MiB |
| alacritty | 35.1 MiB | 42.3 MiB | 0.0 MiB | 0.0 MiB | 9.0 MiB | 86.4 MiB |
| kitty | 58.3 MiB | 41.3 MiB | 0.0 MiB | 0.0 MiB | 3.0 MiB | 102.6 MiB |
| ghostty | 59.9 MiB | 111.9 MiB | 1.0 MiB | 1.0 MiB | 44.0 MiB | 217.9 MiB |
| wezterm | 57.1 MiB | 98.7 MiB | 0.0 MiB | 0.0 MiB | 3.0 MiB | 158.8 MiB |
| rio | 50.4 MiB | 104.6 MiB | 0.0 MiB | 0.0 MiB | 14.0 MiB | 168.9 MiB |

## Throughput

![Throughput](throughput.png)

## Smoothness under load

![Smoothness](smoothness.png)

| Terminal | Frames/s | Median gap | p99 gap | Longest gap | Echo median | Echo p95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| waftty | 111 | 9 ms | 13 ms | 17 ms | 8.2 ms | 16.1 ms |
| waftty quick | 114 | 9 ms | 12 ms | 13 ms | 7.6 ms | 11.6 ms |
| xfce4-terminal | 10 | 103 ms | 126 ms | 126 ms | 84.8 ms | 179.4 ms |
| guake | 10 | 106 ms | 127 ms | 127 ms | 142.8 ms | 178.2 ms |
| alacritty | 120 | 8 ms | 9 ms | 9 ms | 6.9 ms | 11.0 ms |
| kitty | 96 | 8 ms | 17 ms | 17 ms | 19.0 ms | 24.4 ms |
| ghostty | 60 | 17 ms | 17 ms | 17 ms | 13.8 ms | 20.6 ms |
| wezterm | 59 | 17 ms | 25 ms | 25 ms | 41.4 ms | 60.3 ms |
| rio | 120 | 8 ms | 9 ms | 9 ms | 18.1 ms | 21.4 ms |

## CPU

![CPU](cpu.png)

| Terminal | Idle | One line every 16 ms | While 40 MiB print | CPU time for 40 MiB |
| --- | ---: | ---: | ---: | ---: |
| waftty | 0.00% | 8.7% | 143% | 0.30 s |
| waftty quick | 0.00% | 8.9% | 140% | 0.26 s |
| xfce4-terminal | 0.00% | 2.4% | 79% | 0.27 s |
| guake | 0.00% | 3.9% | 84% | 0.31 s |
| alacritty | 0.00% | 2.0% | 103% | 0.31 s |
| kitty | 0.03% | 2.1% | 95% | 0.53 s |
| ghostty | 0.64% | 5.8% | 204% | 0.56 s |
| wezterm | 0.00% | 2.9% | 123% | 1.13 s |
| rio | 0.26% | 1.8% | 97% | 0.31 s |

## Latency and startup

![Latency](latency.png)

![Startup](startup.png)

| Terminal | Plain | SGR | Unicode | Latency median | Latency p95 | Startup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| waftty | 141 MB/s | 228 MB/s | 176 MB/s | 0.6 ms | 0.8 ms | 47 ms |
| waftty quick | 189 MB/s | 247 MB/s | 186 MB/s | 0.5 ms | 0.8 ms | 46 ms |
| xfce4-terminal | 107 MB/s | 118 MB/s | 68 MB/s | 0.7 ms | 1.1 ms | 64 ms |
| guake | 108 MB/s | 138 MB/s | 70 MB/s | 0.4 ms | 0.7 ms | 172 ms |
| alacritty | 125 MB/s | 149 MB/s | 114 MB/s | 1.1 ms | 1.9 ms | 77 ms |
| kitty | 65 MB/s | 109 MB/s | 61 MB/s | 7.6 ms | 11.7 ms | 370 ms |
| ghostty | 175 MB/s | 148 MB/s | 164 MB/s | 23.1 ms | 32.8 ms | 260 ms |
| wezterm | 35 MB/s | 65 MB/s | 38 MB/s | 21.5 ms | 24.9 ms | 111 ms |
| rio | 209 MB/s | 204 MB/s | 136 MB/s | 9.6 ms | 15.6 ms | 162 ms |
