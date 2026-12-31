# phantom-charts

Charts for the terminal. They are painted, smooth and with real type, where the terminal shows pictures, and drawn in letters where it does not. Point at a bar and it says its numbers.

![A page of charts in a terminal. The pointer goes over bars, a line and rows, and a box says the numbers of each. New numbers let the bars grow, and at the end the same page stands there in letters](docs/film.webp)

## Start

```sh
git clone https://github.com/axsaucedo/phantom-charts && cd phantom-charts
make setup    # once: fetches the crates
make run      # the page above, live: point at it or click, l for letters, q to end
make print    # the same page printed like a line of text, which scrolls away and comes back
```

`cargo install phantom-charts --locked` puts only the program, `charts`, into `~/.cargo/bin`. Below, type `charts` then in place of `target/release/charts`. Version 0.1.0 there does not know the second part of a bar yet, as in [week.json](examples/week.json), nor several with names, numbers under 0, an axis of its own or a CSV file, and a clone does. It takes a page as `charts < page.json`, `charts --live page.json` and `charts --png page.png < page.json`.

The live page is as tall as your window, and what has no room is left out from the end. In tmux you get letters, and no pointing.

You need [Rust](https://rustup.rs), `git`, and for the pictures a Mac with [Ghostty](https://ghostty.org).

Then with numbers of your own. From a CSV file, one line draws one chart:

```sh
target/release/charts examples/times.csv --line day ms --by service --title "Response time, ms"
```

`--bars` and `--rows` draw the other kinds, and `charts --help` says how. A page of several charts is JSON:

```sh
echo '{"charts": [{"kind": "bars", "title": "Commits", "values": [3, 8, 5, 13]}]}' > page.json
target/release/charts page.json                            # here: a picture, or letters
target/release/charts page.json --live                     # live. It follows the file
target/release/charts page.json --png page.png --size 1040x500 --ground "#0d0718"
```

## What it can do

- **Kinds:** a large number with its curve, smaller numbers, bars, a line, and rows with names. On them a target, an earlier time, a darker part, a second one on top of it, hours of rest, and a value that is not finished yet.
- **Several with a name each:** up to 7 lines in one chart, or bars side by side or on each other.
- **Not counted is not zero.** `null` is a gap, and 0 stands on the ground line.
- **Below 0,** bars go down and rows to the left. A line can have an axis of its own, such as from 0.9 to 1.
- **A day that is missing in a CSV file is a gap,** as is a week, a month or an hour.
- **Letters are drawn from the numbers,** not from the picture, so labels and peaks stay readable. Into a pipe or a file you get plain ones, which a program can read too.
- **For other programs:** `--png` writes a picture with light text on a clear ground, for a dark page or with `--ground`, and prints where each bar, point and row is, as JSON. A page takes about 50 ms.
- **For Rust:** the library `charts` gives you the shapes or the letters, and its code uses no other crate. Only the program does, to paint, and on a Mac cargo builds those crates too. Put `phantom-charts = "0.1"` into your `Cargo.toml`, and begin with `charts::Page::read`.

[PAGE.md](docs/PAGE.md) describes the JSON. [day.json](examples/day.json), [month.json](examples/month.json), [week.json](examples/week.json), [named.json](examples/named.json) and [below.json](examples/below.json) can be copied. All their numbers are made up.

## In letters

```text
Commits an hour               darker: fixes, grey: the day before
                                  █96
                                ▃ █
                        ▂       █ █
                        █ ▅     █ █ ▇⡀target 60
                  ╌╌╌╌▂╌█╌█⠄╌╌╌╌█⠒█⠔█⠠╌╌╌╌╌╌
 50 ··················█·█⠊█⠈⡀·▄⡐█·█·█·▁·············
                      █⠊█ █ ⠐⡠█ █ █ █ █
                     ⠠█ █ █ ▆ █ █ █ █ █⠑⢄
                    ▇⠂█ █ █ █ █ █ █ █ █ ▃⢁
                  ⢀⠔█ █ █ █ █ █ █ █ █ █ █ ▂ ▆
                 ⠠▄ █ █ █ █ █ █ █ █ █ █ █ █⠤█⢀▆⣀▁
  0 ▂⣀▁⣀▁⣀▁⣀▁⣀▁⠤▄⠁█·█·█·█·█·█·█·█·█·█·█·█·█·█⠁█·█⠒▅⣀
    00  02  04  06  08  10  12  14  16  18  20  22
```

## Not there yet

- **Pictures need a Mac,** since its own drawing paints them. The rest should build on Linux, and nobody has tried that.
- **Terminals:** tried in Ghostty's protocol inside ph (phactory), an IDE for agents that runs in the terminal. Ghostty by itself and kitty should work, and nobody has tried them.
- **In ph, click or drag.** It does not pass on the pointer without a button yet. With `ph` installed, `make test-hover` says whether yours does.
- There are no pies, no 3D and no second axis, [on purpose](adrs/charts.md).

## How it is checked

- `make test` runs 43 tests in Rust and 12 checks in a terminal that is played. They hold that every bar, point and row stands where its number says, that nothing leaves its card from 40 to 169 columns, that the letters show the same peaks and numbers, that new numbers show by themselves, and that 95 of 100 marks follow the pointer within 50 ms. It needs Python with Pillow.
- `make test-ph` does it inside a ph of its own, and also prints a page, scrolls it away and back, and shows a saved one with `cat`.
- `make test-all` runs all of these, and `make lint` lets no warning of clippy and no other format through. Both have to be green before a merge.

[adrs/charts.md](adrs/charts.md) says how it is built and why, and [adrs/others.md](adrs/others.md) what others do.

## Licence

[Apache 2.0](LICENSE)
