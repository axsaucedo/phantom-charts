# What a page can hold

A page is JSON: a title, a note, and a list of charts from top to bottom. Three examples can be copied: [a day](../examples/day.json), [a month](../examples/month.json) with days that were not counted and one that is not finished, and [a week](../examples/week.json) whose bars have a second part. All numbers in them are made up.

```sh
target/release/charts examples/day.json --png day.png --size 1040x1551
target/release/charts examples/day.json --letters --size 65x47
```

The size is in pixels for a PNG and in cells for letters. A cell is 16 by 33 pixels. The ground of the PNG is clear and the text on it light, so it needs a dark one: `--ground "#0d0718"` paints it. A page wider than about 1,500 pixels gets two columns. What has no room is left out from the end. Without a size, a page is 65 by 47 cells, and a line or bars alone 65 by 16. Rows alone are as high as they need. More rows than fit into 20,000 pixels are an error.

`target/release/charts --live page.json` shows the page in the terminal with the numbers under the pointer, and follows the file: write a new one, and the picture changes.

## The charts

| kind | what it is | what it takes, besides `kind`, `title` and `colour` |
|---|---|---|
| `large` | a large number, with its values as a small curve | `value`, `of`, `under` (a list of lines), `values`, `labels`, `spans`, `unit`, `now` |
| `number` | a smaller number, two side by side | `value`, `of` |
| `bars`, `line` | one mark for each value | `values`, `labels`, `spans`, `unit`, `note`, `target`, `target_name`, `earlier`, `earlier_name`, `now`, `series`, `from`, `to`, and for bars `rest`, `part`, `part_name`, `second`, `second_name`, `stacked` |
| `rows` | a bar that lies, with its name and number | `rows` (each `name`, `value`, `earlier`, `note`), `unit`, `note`, `earlier_name` |

- **`values`**: `null` was not counted, and is a gap in a line and a small grey dot under bars. 0 stands on the ground line. A number under 0 goes down from it, or in rows to the left, as in [below.json](../examples/below.json). A bar of parts, with `part` or `stacked`, has none.
- **In letters,** bars that have no column each, such as those of a year, are drawn as a line, so that none is left out. A stack drawn so shows each of its parts, and no sum. A `part` and a `second` are not drawn then, only the whole value.
- **`now`**: the place, from 0, of the value that is not finished. It is paler, and what comes after it stays empty.
- **`from`**, **`to`**: where the axis begins and ends, for a line that would look flat from 0, such as `"from": 0.9`. Such a line has no fill, since a fill says how much. Bars stand on 0, so their `from` is at most 0. A number outside is an error.
- **How numbers are written:** with one digit after the point, and with three or more where all of a chart lies within 1, such as 0.912.
- **`target`**: one number for all, or a list with one for each value. It steps where it changes, and `null` is a gap.
- **`earlier`**: the same span before, as a thin grey line. In rows it is a thin grey bar.
- **`rest`**: `[[2, 6]]` is darker from the third value to the sixth.
- **`part`**: the darker foot of a bar, such as the fixes among the commits.
- **`second`** stands on `part`, and is an amount of its own, not a sum: with `part` 5 and `second` 3, a bar of 10 has 2 left over. The bar then has 3 shades, the foot the strongest and what is left over the palest, and in letters `█`, `▒` and `░`. The number over the bars is then that of the highest foot, and stands over its bar. The box at the pointer names `part` and `second`. What is left over has no name there, so say in `note` what it is. More than the value together, or `second` without `part`, is an error.
- **`series`** takes the place of `values` for several lines, or several bars at each place, as in [named.json](../examples/named.json): `[{"name": "search", "values": [212, 218]}]`, each with a `colour` if you like. There are 7 at most, all as long as each other. Their names stand at the right, and at a line with its last number. It does not go with `earlier`, `part`, `second` or a `colour` of the chart.
- **`stacked`**: `true` puts the bars of a place on each other, the first at the foot, and the number over the highest is the sum. Without it they stand side by side. In letters each is filled in its own way, `█`, `▒`, `░`, and where a place has no column for each, they are lines. A stack in which one was not counted has a small grey dot over it, or a `?` in letters, since its height is not the whole.
- **`labels`** stand under the marks, and an empty one is not written. **`spans`** are the longer names for whoever has the pointer.
- **`colour`**: `purple`, `blue`, `pink`, `amber`, `green`, `red`, `grey`, or `#rrggbb`.

A control character in a text or a name is a blank, a new line too.

A name that is not known, or a list of the wrong length, ends with one line on standard error, no picture, and exit code 1.

## One chart from a CSV file

The first line of the file names the columns, and one line of words says what to draw:

```sh
target/release/charts examples/times.csv --line day ms --by service --title "Response time, ms"
```

- **`--line X Y`**, **`--bars X Y`** and **`--rows NAME NUMBER`** say the kind and the columns. Several columns of numbers give a line or a bar each.
- **`--by COLUMN`** gives a line or a bar for each name in that column, and **`--stacked`** puts bars on each other.
- **`--title`**, **`--from`** and **`--to`** are as in a page.
- **Commas, tabs or semicolons** stand between the cells, and a cell in quotes can hold them. Numbers have a point, and no comma.
- **An empty cell,** `null` or `NA` was not counted. So was a place that one name has and another has not.
- **Nothing is added up.** The same place twice for one name is an error with its line, since adding, the average and the last one give different charts.
- **Times** such as `2026-12-31`, `2026-12` or `2026-12-31T10:00` stand at their true distance, in their order. A day, a week, a month or an hour that is missing between two others is a gap. So weekends break a line that has none. Times without an even step, such as those of a log, have to be rounded first. A month that ends earlier has its last day in the place of the 30th or 31st. A time with a zone such as `+01:00` is an error. So is a word where more than half of the places are times. With fewer times, all places are words: each keeps its label, and they stand evenly in the order of the file.
- **Numbers** go up from left to right and stand evenly. Other places stand in the order of the file.

`--letters`, `--png`, `--picture` and `--live` go with it as with a page.

## Where each mark is

With `--png`, standard output has one line of JSON. `charts` holds the box of each chart, or `null` for one that had no room. `areas` holds each bar, point and row:

```json
{"chart":3,"index":15,"x":658,"y":420,"width":38.7,"height":369.5,
 "mark":{"x":663.8,"y":448,"width":27.1,"height":299.5},
 "label":"15:00 to 16:00",
 "values":[{"name":"commits","value":96},{"name":"of them fixes","value":16},
           {"name":"target 60","value":60},{"name":"the day before","value":58}]}
```

`x`, `y`, `width` and `height` are where the pointer finds it, larger than the mark. `mark` is the bar itself. A point of a line has a `mark` without a size. With `series` there is one area for each place, `values` has a number for each name, and `mark` is that of the highest point, or of all bars of the place together.
