# What others built, and what we take

Read in December 2026. None of them was run.

## How charts look and behave on the web

| From | What |
|---|---|
| [Chart.js](https://www.chartjs.org/) | The [box with a coloured square for each value](https://github.com/chartjs/Chart.js/blob/master/docs/configuration/tooltip.md), found by [the nearest hour and not the exact bar](https://github.com/chartjs/Chart.js/blob/master/docs/configuration/interactions.md). Ours finds the nearest hour too |
| [Apache ECharts](https://github.com/apache/echarts/blob/master/src/component/tooltip/TooltipModel.ts) | A line or shadow at the pointer's place, and a box beside it |
| [uPlot](https://github.com/leeoniya/uPlot) | [One pointer for several charts](https://leeoniya.github.io/uPlot/demos/sync-cursor.html). It has no animation at all, and neither has ours |
| [Grafana](https://grafana.com/docs/grafana/latest/panels-visualizations/visualizations/stat/) | The large number with a small graph behind it |
| [ntcharts](https://github.com/NimbleMarkets/ntcharts) and [grafatui](https://github.com/fedexist/grafatui) | Letters must be drawn from the numbers. Shrunk from a picture, nobody can read them |

## Charts in a terminal

| Project | What it does | What we take |
|---|---|---|
| [plotui](https://github.com/sebaheg/plotui), Rust, since July | Real pixels, live, zoom ([in the browser](https://plotui.xyz/examples.html)). Without pixels [only a notice](https://github.com/sebaheg/plotui/blob/main/docs/content/docs/terminals.mdx) | The closest to this, but no fallback, and very young |
| [ntcharts](https://github.com/NimbleMarkets/ntcharts), Go | Letters, some [pixels](https://github.com/NimbleMarkets/ntcharts/blob/v2.11.0/examples/README.md#chart-picture). [One description](https://github.com/NimbleMarkets/ntcharts/blob/v2.11.0/spec/README.md) for terminal and web | The one description, as plain JSON. Not its fallback, see below |
| [grom](https://github.com/qf-studio/grom), Go | Grafana's panels in braille. [Its film](https://github.com/qf-studio/grom/blob/main/docs/demo.gif) shows a board for agents | Numbers on top, graphs below |
| [grafatui](https://github.com/fedexist/grafatui), Rust | Reads Grafana's dashboards, [with a cursor to compare values](https://github.com/fedexist/grafatui/blob/main/.github/assets/inspect.png) | The cursor |
| [ratatui](https://github.com/ratatui/ratatui/blob/main/ratatui-core/src/symbols/marker.rs) and [btop](https://github.com/aristocratos/btop) | The usual charts in letters, in steps from braille down to blocks | The steps. Both let the user choose one |
| [uPlot](https://github.com/leeoniya/uPlot), web | Very fast. [Keeps the lowest and highest value](https://github.com/leeoniya/uPlot/blob/master/src/paths/linear.js) of each column | The same for the letters, or a peak gets lost |

**The lesson that decides the design:** the fallback comes from the data. [ntcharts](https://github.com/NimbleMarkets/ntcharts/blob/v2.11.0/examples/chartpicture/demo.gif) shrinks a finished picture, and no number can be read. [grafatui](https://github.com/fedexist/grafatui/blob/main/.github/assets/inspect.png) draws from the data.

- [Andrew Courtice](https://dev.to/andrewcourtice/i-built-a-chart-for-the-web-then-rendered-it-in-my-terminal-by-changing-one-line-42no) drew one chart in the browser and in braille. All places follow from the size of the surface, and nothing is fixed.
- [Geir Isene](https://isene.org/2026/07/Pictures-Out-Of-Text.html) found a tool that waited 5 seconds for a terminal that never answered. So we ask once, and do not wait long.
- [Alex Towell](https://dev.to/queelius/dapple-terminal-graphics-composed-4ba2) saw pixels break inside Claude Code, and uses braille there. So agents need the letters too.
- **Grafana** says that [a panel answers one question](https://grafana.com/docs/grafana/latest/dashboards/build-dashboards/best-practices/) and that stacked graphs mislead. Its [number with a small graph behind it](https://grafana.com/docs/grafana/latest/panels-visualizations/visualizations/stat/) is our large number.
