# varint-codec

Unsigned LEB128 varints from the command line. The tool turns decimal
numbers into the compact byte form used by protobuf and several binary log
formats, and turns the hex back into decimal.

## Quick start

```console
$ varint encode 300
ac 02
$ varint decode ac02
300
```

## Commands

| Command | Arguments | Output |
| --- | --- | --- |
| `encode` | one or more decimal `u64` values | lowercase hex bytes, space separated |
| `decode` | one hex byte string, spaces and `_` allowed | decimal values, space separated |
| `help` | none | usage text |

`encode` writes the varints back to back, so several numbers can be packed
into a single call:

```console
$ varint encode 0 1 127 128 300
00 01 7f 80 01 ac 02
```

`decode` rejects an odd digit count, non-hex characters, and any value that
needs more than ten bytes.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | command completed, result on stdout |
| 1 | bad number, bad hex, or a truncated or overflowing varint |
| 2 | missing or unknown command, usage printed to stderr |

## Sample session

```console
$ varint decode ff ff ff ff ff ff ff ff ff 01
18446744073709551615
$ varint decode ff 01
255
$ varint decode zz
varint: bad hex: not a hex digit: z
$ echo $?
1
```

## Layout

- `src/codec.rs` - encode, decode, streaming decode, and inline tests
- `src/cli.rs` - argument parsing, hex helpers, and inline tests
- `src/main.rs` - thin wrapper that maps results onto exit codes

## Development

```console
$ cargo test
```

Tests live next to the code they cover and exercise round trips across the
`u64` range, truncation, overflow, and malformed hex input. The crate has no
dependencies outside `std`.

## License

MIT. See `LICENSE`.
