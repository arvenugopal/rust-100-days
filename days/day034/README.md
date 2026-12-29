# Day 034: Traits & Implementations

**Goal:** define shared behaviour and implement it for several types.

## Theory
- `trait HealthCheck { fn name(&self) -> String; fn check(&self) -> Result<String, String>; }` lists what a type must provide.
- `impl HealthCheck for TcpCheck { .. }` provides it for one type.
- Use it two ways:
  - **generics** (`fn run<C: HealthCheck>(c: &C)`): the type is fixed at compile time, fastest;
  - **trait objects** (`Box<dyn HealthCheck>`): mix different types in one list, chosen at run time.
- Standard traits work the same way. Implement `fmt::Display` and `{}` printing and `.to_string()` work.
- You can implement your own trait for standard types, and standard traits for your own types, but not a standard trait for a standard type.

## Code in `main.rs`
- `TcpCheck` and `DiskCheck` both implement `HealthCheck`.
- `run_all(&[Box<dyn HealthCheck>])` runs a mixed list and formats OK/FAIL lines.
- `DiskCheck` also implements `Display`.

## Exercise
Add `HttpCheck { url, status }` and implement `HealthCheck` for it: healthy for any 2xx status. Add it to the list in `main` without changing `run_all`.

## Run it
```bash
cd days/day034
rustc --edition 2021 --test main.rs -o /tmp/day034_test && /tmp/day034_test
rustc --edition 2021 main.rs -o /tmp/day034 && /tmp/day034
```
