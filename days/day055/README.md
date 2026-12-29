# Day 055: Environment Variables

**Goal:** read settings from environment variables with defaults and validation, in a way you can test.

## Theory
- `std::env::var("NAME")` returns `Result<String, VarError>`. It is `Err` when the variable isn't set (or isn't valid UTF-8).
- Environment variables are how most programs get settings in containers and on servers: a port, a log level, a feature switch. Secrets such as API keys usually arrive this way too.
- Always have a default for optional settings, and a clear error for required ones that are missing or malformed.
- Read all variables once at startup into a `Config` struct. The rest of the code takes the struct, not the environment.
- For tests, make the loader take a **lookup function** (`Fn(&str) -> Option<String>`) instead of calling `env::var` directly. Tests pass a closure over a `HashMap`, and `main` passes one that calls `env::var`. Changing the real environment in tests is unsafe because tests run in parallel.
- `env::vars()` lists every variable. Never print secrets: show that a key is set, not its value.

## Code in `main.rs`
- `Config` has an app name, a worker count, a debug switch and an optional API key.
- `load_config(lookup)` fills it in with defaults, parses numbers and booleans, and returns an error naming the variable that was wrong.
- `describe` prints the config with the key hidden.
- `main` uses the real environment. Try `APP_WORKERS=8 APP_DEBUG=yes /tmp/day055`.

## Exercise
Add a required `APP_REGION` setting that must be one of `in`, `sg` or `my`, and tests for a missing value and a wrong value.

## Run it
```bash
cd days/day055
rustc --edition 2021 --test main.rs -o /tmp/day055_test && /tmp/day055_test
rustc --edition 2021 main.rs -o /tmp/day055 && /tmp/day055
```
