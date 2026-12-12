# Anakata - by mainbc

An esoteric, C-like programming language whose memory is four-dimensional.

*Ana* and *kata* are the names given to the two directions along the fourth axis in the literature on the fourth dimension. Anakata has two engines:

- `.ak` files: a small C-like language with variables, functions, recursion and an unbounded 4D memory `m[x, y, z, w]`.
- `.akg` files: a Befunge-style grid language where the program itself lives in a 4D grid and the instruction pointer moves along four axes.

## Build

```sh
cargo build --release
./target/release/anakata examples/fib.ak
```

## The C-like language (`.ak`)

```c
int f(int n) {
    if (n < 2) return n;
    return f(n - 1) + f(n - 2);
}

int main() {
    for (int i = 0; i < 15; i++) {
        printi(f(i));
        putc(' ');
    }
    putc('\n');
    return 0;
}
```

Supported:

- one type, `int` (64-bit, wrapping arithmetic)
- functions, recursion, global and block-scoped local variables
- `if`/`else`, `while`, `for`, `break`, `continue`, `return`
- C operators and precedence, with short-circuit `&&` and `||`
- `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `++`, `--` as statements
- character literals and escapes (`'a'`, `'\n'`), hex literals

### 4D memory

`m[x, y, z, w]` is an unbounded sparse memory of 64-bit cells, all initially zero. Coordinates can be negative or huge. Fewer than four indices are padded with zeros, so `m[i]` is a plain 1D array.

```c
m[1000000, -5, 7, 99] = 42;
printi(m[1000000, -5, 7, 99]);
```

### Built-ins

| Call | Effect |
|---|---|
| `putc(c)` | write one byte |
| `printi(n)` | write a number |
| `puts("text")` | write a string literal |
| `getc()` | read one byte, `-1` at end of input |
| `exit(n)` | flush and exit with status `n` |

The return value of `main` is the process exit status.

Not supported yet: other types, structs, real pointers, files, networking.

## The grid language (`.akg`)

The source is a 4D grid. Rows are `y`, columns are `x`. A line containing only `---` starts the next `z` plane, and a line containing only `===` starts the next `w` block. The instruction pointer starts at the origin moving along `+x` and wraps around the edges.

| Instruction | Effect |
|---|---|
| `> <` | move along ±x |
| `v ^` | move along ±y |
| `u d` | move along ±z |
| `a k` | move along ±w (ana, kata) |
| `0-9` | push a digit |
| `+ - * / %` | arithmetic |
| `` ` `` | push 1 if second > top, else 0 |
| `:` `\` `r` `$` | dup, swap, rotate three, drop |
| `!` | logical not |
| `_` `\|` `~` `#` | conditional direction on x, y, z, w |
| `?` | random direction |
| `;` | skip the next cell |
| `.` `,` | print number, print byte |
| `&` `i` | read number, read byte |
| `"` | string mode |
| `g` `p` | read / write a cell by `x y z w` (unbounded) |
| `@` | halt |

Hello world:

```
55+"aloH"a
===
         >,,,,,@
```

## License

MIT
