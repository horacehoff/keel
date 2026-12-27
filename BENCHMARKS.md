# Keel benchmarks
> Keel is still experimental, and more optimizations are still to come.

All times are measured with [hyperfine](https://github.com/sharkdp/hyperfine) (`--runs 150 --warmup 10`). All benchmarks are run on a 2021 M1 Pro Macbook Pro with 16GBs of ram.

Keel release binaries are built with PGO, and the instrumented binary is trained on representative Keel programs, including smaller-input versions of some benchmarks shown here.
The PGO workflow is visible [here](.github/workflows/release.yml).

Native binaries are built with `-O2`. The compiler used is Clang.


## Benchmarking Keel yourself

Make sure you have Keel, [Python](https://www.python.org/downloads/), LuaJIT, [Hyperfine](https://github.com/sharkdp/hyperfine), and a C compiler installed.

To benchmark Keel yourself:
1. download the latest Keel release or compile it yourself with PGO
2. download the `benchmarks` folder from this repository and place it right next to the `keel` and `keel-pkg` executables
3. compile `benchmarks/ffi/ffi.c` into a dynamic library of the same name in the same folder with `-O2`
4. temporarily copy the built dynamic library right next to the `keel` and `keel-pkg` executables (because of Python/LuaJIT dynamic library folder loading shenanigans)
5. modify `benchmarks/ffi/ffi.py` and `benchmarks/ffi/ffi.lua` to use the appropriate dynamic library extension (platform-dependent)
6. compile any C files with `-O2`, with the same name, and in the same folder (if you use the default suite, then you need to compile `binary-trees.c`, `fib.c`, `fizzbuzz.c`, `iter_fib.c`, `nbody.c`, `sqrt.c`)
7. run the following command: `./keel bench --show-output fizzbuzz && ./keel bench iter_fib fib nbody=500000 binary-trees=16 quicksort sqrt matmul string_concat string_building fizzbuzz stdlib ffi_baseline ffi` (for a shorter run, add `-w 10 -r 50` to both commands)


## Benchmark results
### Iterative fib(46) x 200000

| Keel | Python 3.15.2 | LuaJIT (-joff) | Native (C) |
| --- | --- | --- | --- |
| [iter_fib.kl](/benchmarks/iter_fib/iter_fib.kl) | [iter_fib.py](/benchmarks/iter_fib/iter_fib.py) | [iter_fib.lua](/benchmarks/iter_fib/iter_fib.lua) | [iter_fib.c](/benchmarks/iter_fib/iter_fib.c) |
| 40.9ms | 1029ms | 69.4ms | 12.4ms |


### Recursive fib(10,15,20,25,30,33)

| Keel | Python 3.15.2 | LuaJIT (-joff) | Native (C) |
| --- | --- | --- | --- |
| [fib.kl](/benchmarks/fib/fib.kl) | [fib.py](/benchmarks/fib/fib.py) | [fib.lua](/benchmarks/fib/fib.lua) | [fib.c](/benchmarks/fib/fib.c) |
| 92.0ms | 403.1ms | 181.7ms | 16.3ms |


### N-body (N=500000)
Based on [this benchmark from The Computer Language Benchmarks Game](https://benchmarksgame-team.pages.debian.net/benchmarksgame/description/nbody.html#nbody) and [the fastest Lua implementation](https://benchmarksgame-team.pages.debian.net/benchmarksgame/program/nbody-lua-2.html).

| Keel | Python 3.15.2 | LuaJIT (-joff) | Native (C) |
| --- | --- | --- | --- |
| [nbody.kl](/benchmarks/nbody/nbody.kl) | [nbody.py](/benchmarks/nbody/nbody.py) | [nbody.lua](/benchmarks/nbody/nbody.lua) | [nbody.c](/benchmarks/nbody/nbody.c) |
| 373.4ms | 2509ms | 458.5ms | 48.9ms |

### Binary trees (N=16)
Based on [this benchmark from The Computer Language Benchmarks Game](https://benchmarksgame-team.pages.debian.net/benchmarksgame/description/binarytrees.html#binarytrees).\
Based on [this Python implementation](https://benchmarksgame-team.pages.debian.net/benchmarksgame/program/binarytrees-python3-2.html) and [this Lua implementation](https://benchmarksgame-team.pages.debian.net/benchmarksgame/program/binarytrees-lua-2.html).

| Keel | Python 3.15.2 | LuaJIT (-joff) | Native (C) |
| --- | --- | --- | --- |
| [binary-trees.kl](/benchmarks/binary-trees/binary-trees.kl) | [binary-trees.py](/benchmarks/binary-trees/binary-trees.py) | [binary-trees.lua](/benchmarks/binary-trees/binary-trees.lua) | [binary-trees.c](/benchmarks/binary-trees/binary-trees.c) |
| 305.6ms | 1149ms | 1005ms | 247.4ms |


### Quicksort (N=10000)

| Keel | Python 3.15.2 | LuaJIT (-joff) |
| --- | --- | --- |
| [quicksort.kl](/benchmarks/quicksort/quicksort.kl) | [quicksort.py](/benchmarks/quicksort/quicksort.py) | [quicksort.lua](/benchmarks/quicksort/quicksort.lua) |
| 265.6ms | 698.8ms | 1755ms |

### Sqrt (N=0 to 9999999)

| Keel | Python 3.15.2 | LuaJIT (-joff) | Native (C) |
| --- | --- | --- | --- |
| [sqrt.kl](/benchmarks/sqrt/sqrt.kl) | [sqrt.py](/benchmarks/sqrt/sqrt.py) | [sqrt.lua](/benchmarks/sqrt/sqrt.lua) | [sqrt.c](/benchmarks/sqrt/sqrt.c) |
| 42.5ms | 1039ms | 167ms | 2.1ms |

### Matmul 120x120

| Keel | Python 3.15.2 | LuaJIT (-joff) |
| --- | --- | --- |
| [matmul.kl](/benchmarks/matmul/matmul.kl) | [matmul.py](/benchmarks/matmul/matmul.py) | [matmul.lua](/benchmarks/matmul/matmul.lua) |
| 16.9ms | 254.8ms | 38.7ms |

### Naive string building (100000 x "Hello, world!")

| Keel | Python 3.15.2 | LuaJIT (-joff) |
| --- | --- | --- |
| [string_concat.kl](/benchmarks/string_concat/string_concat.kl) | [string_concat.py](/benchmarks/string_concat/string_concat.py) | [string_concat.lua](/benchmarks/string_concat/string_concat.lua) |
| 3.6ms | 1198ms | 7696ms |

### Idiomatic string building (100000 x "Hello, world!")

| Keel | Python 3.15.2 | LuaJIT (-joff) |
| --- | --- | --- |
| [string_building.kl](/benchmarks/string_building/string_building.kl) | [string_building.py](/benchmarks/string_building/string_building.py) | [string_building.lua](/benchmarks/string_building/string_building.lua) |
| 3.6ms | 27.5ms | 4.6ms |

### FizzBuzz - 1 000 000 iterations

> [!IMPORTANT]
> The C program uses a per-line `printf`.

#### With `--show-output`
| Keel | Python 3.15.2 | LuaJIT (-joff) | Native (C) |
| --- | --- | --- | --- |
| [fizzbuzz.kl](/benchmarks/fizzbuzz/fizzbuzz.kl) | [fizzbuzz.py](/benchmarks/fizzbuzz/fizzbuzz.py) | [fizzbuzz.lua](/benchmarks/fizzbuzz/fizzbuzz.lua) | [fizzbuzz.c](/benchmarks/fizzbuzz/fizzbuzz.c) |
| 1770ms | 2200ms | 1874ms | 2158ms |

#### Default
| Keel | Python 3.15.2 | LuaJIT (-joff) | Native (C) |
| --- | --- | --- | --- |
| [fizzbuzz.kl](/benchmarks/fizzbuzz/fizzbuzz.kl) | [fizzbuzz.py](/benchmarks/fizzbuzz/fizzbuzz.py) | [fizzbuzz.lua](/benchmarks/fizzbuzz/fizzbuzz.lua) | [fizzbuzz.c](/benchmarks/fizzbuzz/fizzbuzz.c) |
| 15.8ms | 317.9ms | 99.1ms | 71.5ms |


### Standard library operations * 100 000

Almost all the functions from the standard library are tested, except file system functions to avoid IO interference.

| Keel | Python 3.15.2 | LuaJIT (-joff) |
| --- | --- | --- |
| [stdlib.kl](/benchmarks/stdlib/stdlib.kl) | [stdlib.py](/benchmarks/stdlib/stdlib.py) | [stdlib.lua](/benchmarks/stdlib/stdlib.lua) |
| 31.6ms | 207.5ms | 253.3ms |

### C FFI call overhead * 10 000 000

FFI call overhead is measured by comparing the execution time of an increment loop entirely in the given language against an equivalent loop that performs the increment through an FFI C function call.
The C function is intentionally trivial so that the measured time reflects the cost of crossing the language-C boundary, not the C computation itself.

[ffi.c](/benchmarks/ffi/ffi.c) (compiled with `-O2`):
```c
int increment(int x) { return x + 1; }
```

| Keel | Python 3.15.2 | LuaJIT (-joff) |
| --- | --- | --- |
| [ffi_baseline.kl](/benchmarks/ffi_baseline/ffi_baseline.kl) | [ffi_baseline.py](/benchmarks/ffi_baseline/ffi_baseline.py) | [ffi_baseline.lua](/benchmarks/ffi_baseline/ffi_baseline.lua) |
| 29.2ms | 574.1ms | 62.8ms |
| [ffi.kl](/benchmarks/ffi/ffi.kl) | [ffi.py](/benchmarks/ffi/ffi.py) | [ffi.lua](/benchmarks/ffi/ffi.lua) |
| 154.8ms | 3420ms | 511.6ms |
| **FFI OVERHEAD** | **FFI OVERHEAD** | **FFI OVERHEAD** |
| 125.6ms | 2845.9ms | 448.8ms |