# How it is built, and why

Numbers go in, and shapes or letters come out. A terminal that shows pictures gets a painted chart, and any other gets one of letters, drawn from the same numbers.

| We do | And not | Because |
|---|---|---|
| **A Rust library of its own,** with a small program around it | A part of a drawing engine | A program that paints by itself takes only the shapes, and any other language calls the program |
| **A few kinds:** a large number, a smaller one, a line, bars, rows with names. On them a target and an earlier time | Pies, 3D, a second axis | They answer "how much", "since when" and "who", and stay readable at 40 columns |
| **A CSV file and one line of words** for one chart, and our own JSON for a page | Vega-Lite, the format of Altair | An agent has its numbers in a table most of the time. Vega-Lite describes far more than we draw |
| **Named lines get their names at their ends,** 7 at most | A legend | Nobody has to look a colour up, and it stays readable without colours |
| **The Mac's own drawing paints** (Core Graphics, Core Text) | [tiny-skia](https://github.com/linebender/tiny-skia), which also runs on Linux | It has the text of the system, and tiny-skia draws no text. The price: pictures only on a Mac so far |
| **The pointer** where the terminal reports it, **a click** everywhere | Only a click | A mark follows within a few milliseconds, and at rest nothing is used |
| **Printing** a picture that stands in the text, by [placeholder characters](https://sw.kovidgoyal.net/kitty/graphics-protocol/#unicode-placeholders) | A picture that floats over the text | It scrolls away and comes back, and `cat` of a saved file shows it again |
| **Letters from the numbers** | [Shrinking the picture](others.md) | Labels and peaks stay readable, also for a program that reads the screen |

The page is plain JSON, described in [PAGE.md](../docs/PAGE.md). A name in it that is not known is an error, since a chart that silently lacks something is worse.

## What is not proven

Plain Ghostty has not been looked at by a person yet, and pictures on Linux do not exist.
