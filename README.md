# weifmt-cli

Small CLI that turns raw wei into a decimal ether string. Integers only, no
floats, no rounding surprises.

## why

JSON-RPC responses and CSV exports hand you wei as huge integers, and every
float round-trip eats the last digits. This keeps the value in u128 and does
the decimal shift by hand.

## behaviour

- `weifmt 1234500000000000000` prints `1.2345`
- trailing zeros are trimmed, so a whole amount prints as `3`, not `3.0`
- `--unit` accepts `wei`, `kwei`, `mwei`, `gwei`, `ether` (default `ether`)
- `--csv` reads `label,amount` rows from stdin and writes `label,formatted`
- blank lines and lines starting with `#` are skipped in CSV mode
- anything that is not a plain base-10 integer exits with code 2
- values above `u128::MAX` are rejected instead of wrapping

## usage

    weifmt 1234500000000000000
    weifmt 1500000000 --unit gwei

CSV pass-through for exports:

    printf 'alice,1000000000000000000\nbob,250000000000000000\n' | weifmt --csv

    alice,1
    bob,0.25

## caveats

- no sign handling, wei balances are unsigned here
- no thousands separators, pipe the output into something else
- CSV fields are split on commas only, no quoting support

## tests

    cargo test
