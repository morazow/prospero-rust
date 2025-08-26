# Prospero Challenge

This is my implementation of the [prospero](https://www.mattkeeter.com/projects/prospero/) challenge.

I picked up this challenge to deep dive into Just in Time (JIT) compilation and code generation. For this, I implemented Virtual Machine (VM) evaluation and two native code generation backends: [LLVM](https://llvm.org) and [AsmJit](https://asmjit.com).

<img src="resources/output.png" alt="Output" width="400" height="400">

## Usage

Build:

```sh
cargo build

# Or with release
cargo build --release
```

The binary `./target/release/prospero` file can be run with following parameters:

```sh
Usage: prospero [OPTIONS] <INPUT_PATH> <OUTPUT_PATH>

Arguments:
  <INPUT_PATH>
          The input file in .vm format

  <OUTPUT_PATH>
          The output file in .ppm format

Options:
  -b, --backend <BACKEND>
          The backend to use for rendering

          Possible values:
          - vm:     Use the Virtual Machine backend
          - llvm:   Use the LLVM JIT backend
          - asmjit: Use the AsmJit backend

          [default: vm]

  -s, --size <SIZE>
          The size of the output image

          [default: 512]

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version
```

Run:

```sh
cargo run -- --backend vm resources/simple.vm simple.ppm

# Or after release build
./target/release/prospero --backend vm resources/simple.vm simple.ppm
```

For example, running with `LLVM` backend:

```sh
./target/release/prospero --backend llvm resources/prospero.vm prospero-llvm.ppm
```

## Evaluation

Simple evaluation on Apple M2 Pro:

```sh
# VM Backend
time ./target/release/prospero -b vm -s 1024 resources/prospero.vm prospero-vm.ppm
369.33s user 6.09s system 99% cpu 6:15.76 total

# LLVM Backend
time ./target/release/prospero -b llvm -s 1024 resources/prospero.vm prospero-llvm.ppm
1.32s user 0.05s system 47% cpu 2.906 total

# AsmJit Backend
time ./target/release/prospero --b asmjit --s 1024 resources/prospero.vm prospero-asmjit.ppm
0.70s user 0.02s system 93% cpu 0.771 total
```

## Miscellaneous

You can use `ffmpeg` tool to convert the [`PPM`](https://en.wikipedia.org/wiki/Netpbm) (P5) format to other image formats, for example:

```sh
ffmpeg -i prospero-llvm.ppm llvm.png
```

## License

[MIT License](LICENSE.txt)
