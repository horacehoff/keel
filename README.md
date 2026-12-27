![Keel logo](assets/banner.png#gh-light-mode-only)
![Keel logo](assets/banner_dark.png#gh-dark-mode-only)

> [!WARNING]
> Keel is under active development; there might be bugs!

**Keel** is a fast, friendly, statically-typed (with type inference) interpreted programming language that blends Rust-like syntax with Python's ease of use. It's ~8x faster than Python, and ~2.7x faster than LuaJIT (-joff) (on average, according to [the benchmarks](BENCHMARKS.md)). On top of full-type inference, it supports optional annotations and ad-hoc polymorphism through monomorphization.

It can call functions from dynamic libraries easily by declaring their signatures in a `dylib` block (per-call overhead is ~22x lower than Python and ~3.5x lower than LuaJIT (-joff)), and it can be [embedded](https://docs.keel-lang.com/language-tour/embedding.html) in other programs through a C ABI.

Keel also has a [VS Code extension](https://marketplace.visualstudio.com/items?itemName=horacehoff.keel) that provides syntax highlighting.

[Website](https://keel-lang.com) | [Docs](https://docs.keel-lang.com)

[Install Keel](#installation) | [Try Keel in your browser](https://keel-lang.com/playground)

[Browse examples/benchmarks](benchmarks/)

## Short example

```rust
struct Point { x: int, y: int }

fn add(a, b) {
    return a + b;
}

fn main() {
    let p = Point { x: 3, y: 4 };
    print(add(p.x, p.y)); // 7
    print(add("Hello, ", "world!")); // Hello, world!

    let nums = [4, 2, 6, 1, 7];
    if nums[0] == 4 {
        nums.sort();
        print(if nums[0] == 1 { nums[0..3] } else { -1 }); // [1,2,4]
    } else {
        throw("Error!");
    }
}
```



## Installation

You can install Keel manually by downloading the desired version from the [releases page](https://github.com/horacehoff/keel/releases/latest), or use one of the following installation commands.

### macOS / Linux

```sh
curl -fsSL https://raw.githubusercontent.com/horacehoff/keel/main/install.sh | sh
```

### Windows

```powershell
irm https://raw.githubusercontent.com/horacehoff/keel/main/install.ps1 | iex
```

## Usage

```sh
keel program.kl    # Run a file
keel               # Start the REPL
keel -v/--version  # Print version
keel -h/--help     # Print help
```

## Benchmarks
![Benchmarks](docs/docs/images/benchmarks.png)

### Build from source (without PGO)
Make sure [Rust](https://rustup.rs/) is installed.

```sh
git clone https://github.com/horacehoff/keel && cd keel && rustup toolchain install && cargo build --release
./target/release/keel myfile.kl
```

## Near-future roadmap
The roadmap can be found [here](ROADMAP.md).

Ad astra per aspera!