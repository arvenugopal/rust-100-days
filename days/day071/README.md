# Day 071: Prompt Templates

**Goal:** fill text templates with named values safely, and build the list of messages an AI model receives.

## Theory
- A **prompt template** is text with named gaps, such as `Hello {{name}}, your order {{order_id}} ships {{date}}.` Filling the gaps from a map keeps the wording in one place and the data separate.
- Fail loudly when a value is missing. Sending a prompt with `{{name}}` still in it wastes a model call and gives odd answers.
- Also report values you were given but the template never used; that's usually a typo in a name.
- Text supplied by users can contain `{{` too. Fill the template in **one pass** over the template text, so a value is never scanned again for gaps.
- Chat models take a list of **messages**, each with a role: `system` (instructions), `user` (the question) and `assistant` (earlier replies). Building that list from typed values beats gluing strings.
- Keep templates as `const` strings or files under version control, and test them like code: a changed template changes behaviour.

## Code in `main.rs`
- `render(template, values)` walks the template once, replaces each `{{name}}`, and returns an error listing missing names.
- `placeholders` lists the names a template needs, in order, without repeats.
- `Message` and `Role` model a chat, and `support_prompt` builds a system message plus a user message for an order question.

## Exercise
Add a default syntax: `{{name|there}}` uses `there` when `name` isn't in the map. Update `render` and `placeholders` and add tests.

## Run it
```bash
cd days/day071
rustc --edition 2021 --test main.rs -o /tmp/day071_test && /tmp/day071_test
rustc --edition 2021 main.rs -o /tmp/day071 && /tmp/day071
```
