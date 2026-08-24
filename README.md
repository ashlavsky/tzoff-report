# tzoff-report

`tzoff-report` reports the UTC offset for a named time zone at an ISO 8601 instant. It uses only the Rust standard library; the zone table and daylight-saving rules are compiled into the binary.

The instant is always interpreted as UTC. Zone names are matched exactly against the built-in table.

## Quick start

```sh
cargo run -- Europe/Berlin --at 2024-03-31T01:30Z
```

Output:

```text
Europe/Berlin   +02:00
```

The example falls after the EU spring transition at 01:00 UTC, so the reported offset is +02:00.

## Command line

Usage:

```text
tzoff <ZONE> --at <INSTANT>
tzoff --list
tzoff --help
```

| Flag / argument | Meaning | Required |
| --- | --- | --- |
| `<ZONE>` | Zone name such as `Europe/Berlin`, `America/New_York`, `Asia/Kolkata`, or `UTC` | yes |
| `--at <INSTANT>` | UTC instant in `YYYY-MM-DDTHH:MMZ` form | yes |
| `--list` | Print known zone names, one per line | no |
| `--help` | Print usage text | no |

Exit codes:

| Code | Meaning |
| --- | --- |
| 0 | Offset printed, or help/list completed |
| 2 | Missing argument, malformed instant, or unknown zone |

## Examples

Fixed-offset zone:

```sh
cargo run -- Asia/Kolkata --at 2024-01-01T00:00Z
```

```text
Asia/Kolkata    +05:30
```

Listing the built-in table:

```sh
cargo run -- --list
```

## Notes on time rules

- The EU rule starts on the last Sunday in March at 01:00 UTC and ends on the last Sunday in October at 01:00 UTC.
- The US rule starts on the second Sunday in March at 07:00 UTC and ends on the first Sunday in November at 06:00 UTC.
- `Asia/Kolkata`, `Asia/Tokyo`, and `UTC` have fixed offsets in this table.
- The parser accepts minute precision only; seconds and historical zone data are outside the current scope.

## Development

The crate has an empty `[dependencies]` section and uses only the Rust standard library.

```sh
cargo test
cargo check --all-targets
```

The integration tests cover epoch parsing, EU and US transition boundaries, fixed half-hour offsets, and unknown zone handling.
