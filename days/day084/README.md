# Day 084: MCP Schema Validation

**Goal:** check `tools/call` arguments against the tool's own JSON Schema before running it, and send every problem back so the model can fix its call.

## Theory
- The `inputSchema` a server publishes in `tools/list` is a promise. Check each call against it before running anything; never assume the client already did.
- A useful validator for tool inputs covers: the arguments are an object; every `required` field is present; each field has the declared `type` (`string`, `number`, `integer`, `boolean`, `array`, `object`); `enum` lists allowed values; `minimum`/`maximum` bound numbers; `additionalProperties: false` rejects unknown fields.
- Report **all** problems at once, each naming the field. One round trip then fixes everything.
- In the current spec, input validation failures are returned as **tool execution errors** (`isError: true`) rather than protocol errors, so the model sees the message and can correct its arguments.
- Validate from the schema itself (data), not from hand-written checks in each tool, so the published schema and the real checks can't disagree.
- Real servers use a JSON Schema crate such as `jsonschema`; this covers the subset tools normally need.

## Code in `main.rs`
- `validate(schema, args)` walks the schema JSON and returns a list of problems.
- `type_ok` checks one value against a JSON type name; whole numbers count as `integer`.
- `call` validates first and only runs the tool when the list is empty; otherwise it returns `isError: true` with every problem.
- The `discount` tool has a required number with a range, an enum and `additionalProperties: false` to exercise each rule.

## Exercise
Support `minLength` and `maxLength` for strings (counted in characters, not bytes), add `"maxLength": 20` to the `code` field and test a code that is too long.

## Run it
```bash
cd days/day084
rustc --edition 2021 --test main.rs -o /tmp/day084_test && /tmp/day084_test
rustc --edition 2021 main.rs -o /tmp/day084 && /tmp/day084
```
