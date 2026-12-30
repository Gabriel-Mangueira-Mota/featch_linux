# Linux Performance & Usage Monitor (Rust)

> **Leia em Português:** [LEIAME.md](./LEIAME.md)

A lightweight terminal tool written in **Rust** that displays real-time Linux system performance and usage metrics—similar to a standard `fetch` utility, though more limited and with admittedly rough ("tenebroso") code under the hood.

It updates once per second (**1 FPS**) and calculates CPU usage across each 1-second interval.

## Displayed Metrics

### Memory
- **Total**
- **Free**
- **Available**
- **Swap**
- **Swap free**

### CPU
- **Name**
- **Cores**
- **Threads**
- **GHz**
- **CPU_usage**

## Project Structure & Architecture

The project is split into focused modules to separate file discovery, I/O, data modeling, calculations, and execution flow:

- [`src/main.rs`](./src/main.rs) — Main application loop and orchestration logic.
- [`src/content.rs`](./src/content.rs) — Locates the relevant Linux virtual filesystem paths/files.
- [`src/read.rs`](./src/read.rs) — Reads and collects raw data from the system files.
- [`src/memory.rs`](./src/memory.rs) — Memory data structures, fields, and logic.
- [`src/cpu.rs`](./src/cpu.rs) — CPU data structures, fields, and `CPU_usage` calculation logic..

## How `CPU_usage` Is Calculated (1-Second Interval)

Linux exposes cumulative CPU jiffy counters in `/proc/stat` (for example, columns such as `user`, `nice`, `system`, `idle`, `iowait`, `irq`, `softirq`, and `steal`). Because these counters accumulate since boot, instant usage requires comparing **two snapshots taken 1 second apart**:

1. **Take Snapshot A** (`t = 0s`): read idle time (`idle + iowait`) and total time (`user + nice + system + idle + iowait + irq + softirq + steal`).
2. **Wait 1 second** (`1 FPS` loop tick).
3. **Take Snapshot B** (`t = 1s`): read idle and total time again.
4. **Compute deltas** between Snapshot B and Snapshot A:
   - $\Delta\text{total} = \text{total}_B - \text{total}_A$
   - $\Delta\text{idle} = \text{idle}_B - \text{idle}_A$
   - $\text{CPU\_usage (\%)} = \frac{\Delta\text{total} - \Delta\text{idle}}{\Delta\text{total}} \times 100$

**Example:**
- Snapshot A: `total = 100_000`, `idle = 80_000`
- *(1 second passes)*
- Snapshot B: `total = 101_000`, `idle = 80_250`
- $\Delta\text{total} = 101\_000 - 100\_000 = 1\_000$ jiffies elapsed in that second
- $\Delta\text{idle} = 80\_250 - 80\_000 = 250$ jiffies spent idle
- $\Delta\text{active} = 1\_000 - 250 = 750$ active jiffies
- $\text{CPU\_usage} = \frac{750}{1\_000} \times 100 = 75.0\%$

## Purpose & AI Usage

The main goal of this project is to practice and improve in **Rust** while working through weak spots—especially with minimal AI assistance.

Even though writing everything completely isolated is tough as a modern beginner, **100% of the code was typed manually**. A simple AI was occasionally used to translate, guide, or save time looking up core functionality in documentation, and tools like Gemini Search and Claude were used sparingly to double-check things (though parts of the codebase are still questionable in quality).

## Documentation & References

- Linux `/proc` filesystem docs: https://docs.kernel.org/filesystems/proc.html
- Official Rust documentation: https://doc.rust-lang.org/stable/

## Challenges Faced

- **Structuring functions and constructors:** Organizing modules, functions, and constructors took a lot of time, with enough compiler errors to make me consider a macro or shortcut just to spam `cargo check`.
- **API integration & AI explanations:** Integrating external APIs is a personal pain point, and AI explanations for wiring APIs together often caused more headaches than help.
- **Error handling, signatures, and debugging:** Handling and managing even expected errors, writing clean function/method signatures, and searching effectively for solutions remain areas I struggle with.

## Future Plans

For the delight of the **0 people** currently tracking this project, I plan to:
- Improve the CLI experience and output.
- Make the program logic clearer, more consistent, and easier to follow.
- Add **uptime** (tempo de uso).
- Add **GPU specs and usage**.
