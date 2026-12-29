# Day 079: Secret Redaction

**Goal:** find and mask secrets and personal data in text before it is logged, stored or sent to a model.

## Theory
- Logs, prompts and tool results often carry things that should never be copied around: API keys, passwords, card numbers, email addresses, phone numbers.
- **Redaction** replaces them with a label such as `[EMAIL]` or `[CARD]`, keeping the text readable but removing the value.
- Detectors work on **tokens** (words split on whitespace) with simple rules: an `@` with a dot after it is an email; a long run of 13 to 19 digits (spaces and dashes allowed) that passes the **Luhn checksum** is a card number; a key prefix like `sk-` or `ghp_` followed by many characters is an API key.
- The Luhn check cuts false alarms: an order number with 16 digits usually fails it.
- Redact **before** writing logs or sending to a model, at the edge, so no later code can forget.
- Over-redacting is safer than under-redacting, but test both directions: real secrets are caught, ordinary text is left alone.
- Real systems add a regex or a dedicated scanner and keep the rules in one shared library.

## Code in `main.rs`
- `luhn_ok` checks the card checksum.
- `redact` walks the text token by token, keeps punctuation around a token, and replaces emails, API keys, long hex strings and `password=...` style values. A second pass joins digit groups so `4111 1111 1111 1111` is treated as one card number.
- `Report` counts what was found, for logging.

## Exercise
Add phone numbers: a token of 10 digits, optionally starting with `+` and a country code (up to 13 digits in all), becomes `[PHONE]`. Make sure a 4-digit year like 2025 is left alone, and add tests.

## Run it
```bash
cd days/day079
rustc --edition 2021 --test main.rs -o /tmp/day079_test && /tmp/day079_test
rustc --edition 2021 main.rs -o /tmp/day079 && /tmp/day079
```
