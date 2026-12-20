# Borno Linux

Borno's offline Bangla input engine in Rust. This is the engine milestone,
not yet a desktop input method. No service, root access, dictionary, or
keyboard-device permissions are needed. Use Rust 1.85 or newer.

```sh
cargo test --locked --offline --workspace
cargo run --locked --offline --quiet -- 'ami banglay likhi'
cargo run --locked --offline --quiet -- --layout avro 'ami banglay likhi'
```

The default Borno converter accepts Romanized Bangla as arguments or UTF-8
stdin and prints UTF-8. Available layouts: Borno, Avro, Khipro Classic,
National/Jatiya (XKB), Probhat (XKB), and Latin. For the two positional layouts
the text converter interprets ASCII as US ANSI key labels; it is not reading
the physical keyboard or the active system keymap.

See [source and layout provenance](SOURCE-PROVENANCE.md).
