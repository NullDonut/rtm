# RTM (Rust task manager)
A rust based implementation of my project [tm](https://github.com/nulldonut/rtm) made from scratch with similar idea but different implementation on top it.
Was to meant to serve as benchmarking standard for my Jai based project.It could also be used as independent tool as it meant to be blazingly fastand more minimal in comparsion to its jai based counterpart.

- Read my blog for more info.
[blogy:0](https://nulldonut.qzz.io/post/migtorust)

## Preview
<img src="one.png" alt="Load failed" width="450">
<img src="two.png" alt="Load failed" width="450">

## Installtion 
### Pre-Built Releases
- Grab the releases from the release page.
- Give it executable perms.
```bash
chmod  +x  <file_name>
```
- Run the project
```
./file_name
```

### Build from source (require cargo)
```bash
git clone https://github.com/nulldonut/rtm
cd rtm
cargo build --release
./target/release/rtm
```

## Usage
```bash
rtm init
rtm add "Task1" "Task2"
rtm edit 23 //Prefix matched
rtm find 23
rtm delete 23
rtm list
rtm help
```

## Benchmarks
- They were done using hyperfine tool

1. help command - almost same
2. add command - rust 2.1x faster
3. list command - rust 2.1x faster
4. delete command  - rust 1.3x faster

Other commands had minor diffrences.

## Similarties and Diffrences
### Similarties
- Main working idea is same i.e. folder based id project management util.
- Command list is almost the same.

### Diffrences
- There are not cross compatible as Jai port has complete YAML parser along with tags where the rust version doesn't these features for sake of simplicity and speed.
- Jai manages a loading dynamic array whereas rust port doesn't have that resulting in better speed in rust.
- Jai port does file by file reading and rust port has buffered reading and writing.
