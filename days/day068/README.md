# Day 068: Middleware & Auth

**Goal:** wrap handlers in middleware for logging, request ids and authentication, so each concern is written once.

## Theory
- **Middleware** is code that runs around every handler: before it (check the caller, add a request id) and after it (log the status, add headers).
- A neat shape for this is a function that takes the request and a `next` function. It can change the request, call `next`, change the response, or **return early** without calling `next` at all, which is how authentication rejects a call.
- Order matters. Put logging outermost so it sees every request, including rejected ones; put authentication before anything that needs to know who the caller is.
- **Authentication** answers "who are you?" (a bearer token in the `Authorization` header). Missing or unknown token: **401 Unauthorized**.
- **Authorization** answers "may you do this?" (roles or permissions). Known user without permission: **403 Forbidden**.
- Pass what middleware learns (the user, the request id) to the handler through the request, not global variables.
- Compare secrets in constant time in real code (the `subtle` crate) so timing doesn't leak how much of a token matched, and never log the token itself.
- In `axum` this is `tower` layers; in `actix-web`, `wrap`. The idea is the same.

## Code in `main.rs`
- `Req` carries headers, plus a `user` and a `request_id` that middleware fills in.
- `Middleware` is `Fn(Req, &dyn Fn(Req) -> Resp) -> Resp`. `Chain::run` builds the call stack so the first middleware added is the outermost.
- `request_id`, `logging` and `auth` are three middlewares; `auth` reads `Authorization: Bearer <token>` and looks the token up.
- The handler greets the user and shows the request id.

## Exercise
Add a `require_role("admin")` check so that `DELETE` requests from a user without the admin role get 403. Add tests for an admin, a normal user and an anonymous caller.

## Run it
```bash
cd days/day068
rustc --edition 2021 --test main.rs -o /tmp/day068_test && /tmp/day068_test
rustc --edition 2021 main.rs -o /tmp/day068 && /tmp/day068
```
