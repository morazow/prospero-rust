# Prospero Challenge

This is my implementation of the [prospero](https://www.mattkeeter.com/projects/prospero/) challenge.

I picked up this challenge to deep dive into Just in Time (JIT) compilation and code generation. For this, I used two backends [LLVM](https://llvm.org) and [AsmJit](https://asmjit.com).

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
          - vm:   Use the Virtual Machine backend
          - llvm: Use the LLVM JIT backend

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
./target/release/prospero --backend llvm resources/prospero.vm prospero.ppm
```

## Evaluation

Simple evaluation on Apple M2 Pro:

```sh
# VM Backend
time ./target/release/prospero --backend vm --size 1024 resources/prospero.vm prospero-vm.ppm
./target/release/prospero --backend vm --size 1024 resources/prospero.vm prospero-vm.ppm  369.33s user 6.09s system 99% cpu 6:15.76 total

# LLVM Backend
time ./target/release/prospero --backend llvm --size 1024 resources/prospero.vm prospero-vm.ppm
./target/release/prospero --backend llvm --size 1024 resources/prospero.vm prospero-vm.pp  1.32s user 0.05s system 47% cpu 2.906 total
```

## License

[MIT License](LICENSE.txt)
