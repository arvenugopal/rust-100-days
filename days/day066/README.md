# Day 066: HTTP Client Concepts

**Goal:** understand what an HTTP request and response look like on the wire, and build and read them with plain strings.

## Theory
- HTTP/1.1 is text. A request is a **request line** (`GET /todos?done=false HTTP/1.1`), then **headers** (`Name: value`, one per line), then an empty line, then an optional **body**.
- A response starts with a **status line** (`HTTP/1.1 200 OK`), then headers, an empty line and the body.
- Lines end with `\r\n` (carriage return + newline). The empty line `\r\n\r\n` separates headers from body.
- `Content-Length` says how many bytes the body has, so the reader knows where it ends. `Content-Type: application/json` says how to read it.
- Header names are case-insensitive: `content-type` and `Content-Type` are the same header.
- Status codes come in classes: 2xx success, 3xx redirect, 4xx the caller's mistake (400 bad request, 401 not logged in, 404 not found, 429 too many requests), 5xx the server's fault. Retry 5xx and 429, never 4xx (Day 70).
- Values in a URL's query string must be **percent-encoded**: a space becomes `%20`, `&` becomes `%26`.
- In real projects an HTTP client crate (`reqwest`, `ureq`) does the writing and parsing. Knowing the format helps you read logs and debug failed calls.

## Code in `main.rs`
- `Request` builds the exact text of a request with `to_wire`, adding `Host` and `Content-Length` for you.
- `parse_response` splits a response into status, headers and body, and checks the body length against `Content-Length`.
- `status_class` and `should_retry` classify status codes.
- `main` builds a request to a to-do service and parses a sample response; nothing goes over the network.

## Exercise
Write `encode_query(&[("q", "rust & go"), ("page", "2")])` that returns `"q=rust%20%26%20go&page=2"`, encoding every byte that isn't a letter, digit, `-`, `_`, `.` or `~`. Use it in `Request::get_with_query`.

## Run it
```bash
cd days/day066
rustc --edition 2021 --test main.rs -o /tmp/day066_test && /tmp/day066_test
rustc --edition 2021 main.rs -o /tmp/day066 && /tmp/day066
```
