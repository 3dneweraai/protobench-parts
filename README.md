# protobench-parts

[Em português](README.pt-BR.md)

The parts that come with [Protobench](https://protobench.3dneweraai.com), a
bench where an Arduino project is built, run and measured in simulation. Each
one is a folder in [`parts`](parts/), and Protobench loads all of them from one
file, [`protobench.library`](protobench.library).

It is a library like any other: whoever wants their own parts makes a repository
like this one, and Protobench opens it by its name. See
[a part of your own](https://github.com/3dneweraai/protobench/blob/main/docs/your-own-parts.md).

## A part

| File | What it says |
| --- | --- |
| `part.json` | Its legs, what is between them, how much it takes, how a hand sets it, what the checker and the guide of assembly need to know, and what its code hears |
| `drawing.json` | How it looks on the bench, and what turns, shines or is pressed |
| `symbol.json` | How it is drawn in a schematic, and what it is in KiCad |
| `guide.json` | All that is told of it, in English and Portuguese |
| `practice.ino` | The sketch that shows it at work |
| `code/` | What it does in time, in Rust, for one that has a memory or a clock. Most have none. |
| `tests/` | Circuits with the part, each with a real sketch and the [scenarios](https://github.com/3dneweraai/protobench/blob/main/docs/scenarios.md) that say what has to happen |

What is told of a part has to fit where it shows: eight letters for `short`, 230
for `what`, 460 for `how`, 30 for a fact, 46 for a reason, and eleven lines of 46
letters for the sketch. `cargo test --test words` says which one does not.

[Parts as packages](https://github.com/3dneweraai/protobench/blob/main/docs/part-packages.md)
says why it is so, and
[the code of a part](https://github.com/3dneweraai/protobench/blob/main/docs/part-code.md)
what the code and the bench say to each other. In Rust,
[`sdk`](sdk/) says it for you.

## Changing one

```bash
./pack.sh
```

builds the code of the parts, checks every folder and writes
`protobench.library`. It needs Rust with the target `wasm32-unknown-unknown`,
and takes the packer from Protobench. Leave `protobench.library` out of the
commit (`git restore protobench.library`): it is written once for each version,
so that two changes do not meet in it. For the same reason, a new part goes in
`library.json` beside the ones it is like, and not at the end.

The tests are run on the modules themselves, by the bench of Protobench:

```bash
cargo test
```

Each circuit in the `tests` of a part is four files of the same name: the
project, `.json`, its sketch, `.ino`, the program made of it, `.hex`, and the
scenarios, `.yaml`. `./sketches.sh` compiles the sketches that changed, and
takes `arduino-cli`.

The code of a part cannot open a file, reach the network or run on without end:
there is no call for that. See [trust](https://github.com/3dneweraai/protobench/blob/main/docs/part-packages.md#trust).

## A version

A tag, `v1.2.0`, is a version. The commit it is on has what `./pack.sh` wrote,
and the CI refuses a tag whose file is not what the folders pack to. Between two
versions, the file there is the one of the last. Protobench keeps a copy of one of them, by its
hash, and a new one gets there by a pull request that changes that copy, with
all the tests of the bench run on it.

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), as you prefer.
