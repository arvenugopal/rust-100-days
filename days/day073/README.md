# Day 073: Tool Schema Definitions

**Goal:** describe a tool's name, purpose and arguments as a schema, write it out as JSON Schema, and check the arguments a model sends.

## Theory
- AI models call your functions ("tools") by name with arguments in JSON. To do that, the model needs a description of each tool: its name, what it does, and its parameters with types.
- The common format for parameters is **JSON Schema**: `{"type":"object","properties":{...},"required":[...]}`. MCP and the major model APIs all use it.
- The description is read by the model, so write it for a reader: what the tool does, when to use it, and what each argument means, with units.
- **Never trust the arguments.** Check them against the schema before calling anything: required fields present, the right types, numbers in range, no unknown fields. Send a clear error back so the model can try again.
- Keep the schema and the code in one place (here, one Rust value) so they can't drift apart. Crates such as `schemars` generate the schema from a Rust struct.

## Code in `main.rs`
- `ToolSpec` and `Param` describe a tool; `Kind` covers string, integer, number and boolean, with optional min and max for numbers.
- `to_json_schema` writes the spec in the usual JSON shape.
- `Value` is a small argument type, and `validate` checks a map of arguments against the spec, collecting every problem.
- `main` defines a `convert_temperature` tool and validates good and bad argument sets.

## Exercise
Add an `Enum(Vec<&'static str>)` kind for string arguments that must be one of a fixed list (for example `unit` must be `"C"` or `"F"`). Write it out as `"enum":[...]` in the schema and reject other values in `validate`.

## Run it
```bash
cd days/day073
rustc --edition 2021 --test main.rs -o /tmp/day073_test && /tmp/day073_test
rustc --edition 2021 main.rs -o /tmp/day073 && /tmp/day073
```
