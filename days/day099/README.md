# Day 099: Observability Metrics

**Goal:** count, time and measure what your program does with counters, gauges and histograms, and export them in the Prometheus text format.

## Theory
- **Logs** (Day 65) tell you what happened in one request. **Metrics** tell you how the whole system is doing: requests per minute, error rate, how slow the slowest calls are.
- Three basic kinds:
  - **Counter**: only goes up (requests served, tool calls, errors). Rates come from comparing two readings.
  - **Gauge**: goes up and down (queue length, active sessions, memory in use).
  - **Histogram**: counts observations in **buckets** (latency under 50 ms, under 100 ms, ...), plus their sum and count. Percentiles are estimated from it.
- **Labels** split a metric by a dimension: `tool_calls_total{tool="add",result="ok"}`. Keep label values few (tool names, status codes), never user ids or free text, or the number of series explodes.
- **Percentiles** describe latency better than averages: p50 is the typical call, p95 and p99 show the slow tail that users notice.
- The **Prometheus text format** (`name{labels} value`, with `# HELP` and `# TYPE` lines) is read by most monitoring tools. Real services use the `prometheus` or `metrics` crates; the format is the same.
- For agents, useful metrics include: steps per run, stop reasons (Day 77), tool errors by tool, tokens and cost per run (Day 72), and approval wait time (Day 96).

## Code in `main.rs`
- `Registry` stores labelled counters and gauges in `BTreeMap`s so output order is stable, and histograms with fixed bucket bounds.
- `observe` adds a value to every bucket whose bound it doesn't exceed (Prometheus buckets are cumulative), plus `+Inf`, sum and count.
- `percentile` estimates a percentile from the buckets by taking the first bucket that reaches the rank.
- `render` writes the whole registry in the Prometheus text format.

## Exercise
Add `percentile_exact(samples, p)` that sorts raw samples and uses the nearest-rank method, then compare it with the bucket estimate for p50 and p95 on the demo data. Test the nearest-rank results.

## Run it
```bash
cd days/day099
rustc --edition 2021 --test main.rs -o /tmp/day099_test && /tmp/day099_test
rustc --edition 2021 main.rs -o /tmp/day099 && /tmp/day099
```
