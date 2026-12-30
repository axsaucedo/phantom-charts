# What a page can hold

A page is JSON: a title, a note, and a list of charts from top to bottom. Three examples can be copied: [a day](../examples/day.json), [a month](../examples/month.json) with days that were not counted and one that is not finished, and [a week](../examples/week.json) whose bars have a second part. All numbers in them are made up.

```sh
target/release/charts --png day.png --size 1040x1551 < examples/day.json
target/release/charts --letters --size 65x47 < examples/day.json
```

The size is in pixels for a PNG and in cells for letters. A cell is 16 by 33 pixels. The ground of the PNG is clear and the text on it light, so it needs a dark one: `--ground "#0d0718"` paints it. A page wider than about 1,500 pixels gets two columns. What has no room is left out from the end.

`target/release/charts --live page.json` shows the page in the terminal with the numbers under the pointer, and follows the file: write a new one, and the picture changes.

## The charts

| kind | what it is | what it takes, besides `kind`, `title` and `colour` |
|---|---|---|
| `large` | a large number, with its values as a small curve | `value`, `of`, `under` (a list of lines), `values`, `labels`, `spans`, `unit`, `now` |
| `number` | a smaller number, two side by side | `value`, `of` |
| `bars`, `line` | one mark for each value | `values`, `labels`, `spans`, `unit`, `note`, `target`, `target_name`, `earlier`, `earlier_name`, `now`, and for bars `rest`, `part`, `part_name`, `second`, `second_name` |
| `rows` | a bar that lies, with its name and number | `rows` (each `name`, `value`, `earlier`, `note`), `unit`, `note`, `earlier_name` |

- **`values`**: `null` was not counted, and is a gap in a line and a small grey dot under bars. 0 stands on the ground line.
- **`now`**: the place, from 0, of the value that is not finished. It is paler, and what comes after it stays empty.
- **`target`**: one number for all, or a list with one for each value. It steps where it changes, and `null` is a gap.
- **`earlier`**: the same span before, as a thin grey line. In rows it is a thin grey bar.
- **`rest`**: `[[2, 6]]` is darker from the third value to the sixth.
- **`part`**: the darker foot of a bar, such as the fixes among the commits.
- **`second`** stands on `part`, and is an amount of its own, not a sum: with `part` 5 and `second` 3, a bar of 10 has 2 left over. The bar then has 3 shades, the foot the strongest and what is left over the palest, and in letters `█`, `▒` and `░`. The number over the bars is then that of the highest foot, and stands over its bar. The box at the pointer names `part` and `second`. What is left over has no name there, so say in `note` what it is. More than the value together, or `second` without `part`, is an error.
- **`labels`** stand under the marks, and an empty one is not written. **`spans`** are the longer names for whoever has the pointer.
- **`colour`**: `purple`, `blue`, `pink`, `amber`, `green`, `red`, `grey`, or `#rrggbb`.

A control character in a text or a name is a blank, a new line too.

A name that is not known, or a list of the wrong length, ends with one line on standard error, no picture, and exit code 1.

## Where each mark is

With `--png`, standard output has one line of JSON. `charts` holds the box of each chart, or `null` for one that had no room. `areas` holds each bar, point and row:

```json
{"chart":3,"index":15,"x":658,"y":420,"width":38.7,"height":369.5,
 "mark":{"x":663.8,"y":448,"width":27.1,"height":299.5},
 "label":"15:00 to 16:00",
 "values":[{"name":"commits","value":96},{"name":"of them fixes","value":16},
           {"name":"target 60","value":60},{"name":"the day before","value":58}]}
```

`x`, `y`, `width` and `height` are where the pointer finds it, larger than the mark. `mark` is the bar itself. A point of a line has a `mark` without a size.
