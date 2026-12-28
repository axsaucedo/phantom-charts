# Working in phantom-charts

Charts for the terminal: numbers go in, and shapes or letters come out.

- **Keep it simple.** The simplest thing that works. Fewer files and fewer lines win.
- **Read first.** [adrs/charts.md](../adrs/charts.md) says why it is as it is, and [docs/PAGE.md](../docs/PAGE.md) what a page can hold. A change of either belongs in the same commit.
- **A chart never lies.** What was not counted is not zero, a curve never swings beyond its points, and every mark stands where its number says. `tests/page.rs` holds that.
- **Letters come from the numbers,** never from the picture.
- **The library paints nothing.** `src/shapes.rs` says where everything stands, and only the program needs the Mac.
- **Wrong input is one line** on standard error, and no picture.
- **After a change of the look, look at it.** `make test` leaves its pictures in `tmp/live/`.
- **All data in the repository is made up.** No real names of projects or people, and no path of one machine.
- **Never weaken, skip or delete a check to make it pass.**
- **Commit in small steps,** with a conventional subject and a body that says why and how it was checked.
- **Writing.** Short plain sentences, no em-dashes, straight quotes, no hard-wrapped Markdown.

Run everything through `make`: `setup` once, then `build`, `run`, `test`, `lint`.

This is the one real file. `AGENTS.md` and `CLAUDE.md` are links to it.
