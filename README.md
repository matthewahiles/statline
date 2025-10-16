# statline

Fast streaming statistics calculator for numerical data.

## Features

- Calculate basic statistics (count, sum, mean, variance, stddev, min, max)
- Read from stdin or files
- Parse specific columns from delimited data

## Installation

### With Nix

```bash
nix run github:matthewahiles/statline
```

## Usage

### Basic usage (stdin)
```bash
seq 1 100 | statline
```

### From file
```bash
statline --file data.txt
```

### Parse specific column
```bash
# Parse 2nd column from CSV/space-delimited data
cat data.csv | statline --col 2
```

## Examples

Calculate statistics for numbers 1-10:
```bash
$ seq 1 10 | statline
count    10
sum      55.0000
mean     5.5000
variance 9.1667
stddev   3.0277
min      1.0000
max      10.0000
```

Parse second column from data:
```bash
$ echo -e "name 10.5\nother 20.0\nthird 15.2" | statline --col 2
count    3
sum      45.7000
mean     15.2333
variance 22.5633
stddev   4.7501
min      10.5000
max      20.0000
```

## Options

- `--file <FILE>` - Input file (default: stdin)
- `--col <COL>` - 1-based column index to parse from each line
- `--help` - Show help information

## License

MIT
