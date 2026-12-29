# Day 067: REST API Routing

**Goal:** route requests to handler functions by method and path, with path parameters, and return the right status codes.

## Theory
- A **router** maps `(method, path pattern)` to a handler. `GET /todos/:id` matches `GET /todos/42` and gives the handler `id = "42"`.
- Match the path segment by segment: a literal segment must be equal, a `:name` segment captures whatever is there.
- Return **404 Not Found** when no pattern matches the path, and **405 Method Not Allowed** when the path matches but not with that method. Getting this right helps the people calling your API.
- Handlers are values: plain `fn` pointers or boxed closures `Box<dyn Fn(&Req, &Params) -> Resp>`. Storing them in a `Vec` keeps routes in the order they were added, so the first match wins.
- REST conventions: `GET /todos` lists, `POST /todos` creates (201), `GET /todos/:id` reads one, `DELETE /todos/:id` removes (204), and a bad id is 400 or 404.
- Frameworks such as `axum` and `actix-web` do the same job with extractors and async handlers. Their routing rules are the ones shown here.

## Code in `main.rs`
- `Router::route(method, pattern, handler)` stores routes; `Router::handle` finds the match and calls the handler, or answers 404 or 405.
- `match_path` compares segments and collects `:params`.
- The handlers manage an in-memory to-do list kept in a `RefCell` inside `App`.

## Exercise
Add `DELETE /todos/:id` that removes a to-do and returns 204, or 404 if the id doesn't exist. Add a test for both cases and for the 405 you'd get from `PUT /todos/1`.

## Run it
```bash
cd days/day067
rustc --edition 2021 --test main.rs -o /tmp/day067_test && /tmp/day067_test
rustc --edition 2021 main.rs -o /tmp/day067 && /tmp/day067
```
