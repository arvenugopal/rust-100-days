// Day 067: REST API routing
// A router maps (method, path pattern) to a handler and pulls :params out of
// the path. No match is 404; a path that exists with another method is 405.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub struct Req {
    pub method: String,
    pub path: String,
    pub body: String,
}

impl Req {
    pub fn new(method: &str, path: &str, body: &str) -> Self {
        Req {
            method: method.into(),
            path: path.into(),
            body: body.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resp {
    pub status: u16,
    pub body: String,
}

pub fn resp(status: u16, body: &str) -> Resp {
    Resp {
        status,
        body: body.to_string(),
    }
}

pub type Params = HashMap<String, String>;
type Handler = Box<dyn Fn(&Req, &Params) -> Resp>;

/// Some(params) when the path fits the pattern.
pub fn match_path(pattern: &str, path: &str) -> Option<Params> {
    let pat: Vec<&str> = pattern.trim_matches('/').split('/').collect();
    let got: Vec<&str> = path
        .split('?')
        .next()?
        .trim_matches('/')
        .split('/')
        .collect();
    if pat.len() != got.len() {
        return None;
    }
    let mut params = Params::new();
    for (p, g) in pat.iter().zip(&got) {
        if let Some(name) = p.strip_prefix(':') {
            if g.is_empty() {
                return None;
            }
            params.insert(name.to_string(), g.to_string());
        } else if p != g {
            return None;
        }
    }
    Some(params)
}

#[derive(Default)]
pub struct Router {
    routes: Vec<(String, String, Handler)>,
}

impl Router {
    pub fn route(
        &mut self,
        method: &str,
        pattern: &str,
        h: impl Fn(&Req, &Params) -> Resp + 'static,
    ) {
        self.routes
            .push((method.to_string(), pattern.to_string(), Box::new(h)));
    }

    pub fn handle(&self, req: &Req) -> Resp {
        let mut path_exists = false;
        for (method, pattern, handler) in &self.routes {
            if let Some(params) = match_path(pattern, &req.path) {
                if *method == req.method {
                    return handler(req, &params);
                }
                path_exists = true;
            }
        }
        if path_exists {
            resp(405, "method not allowed")
        } else {
            resp(404, "not found")
        }
    }
}

#[derive(Default)]
pub struct Todos {
    next_id: u32,
    items: Vec<(u32, String)>,
}

pub fn app() -> Router {
    let db = Rc::new(RefCell::new(Todos {
        next_id: 1,
        items: Vec::new(),
    }));
    let mut r = Router::default();

    let d = Rc::clone(&db);
    r.route("GET", "/todos", move |_, _| {
        let list: Vec<String> = d
            .borrow()
            .items
            .iter()
            .map(|(id, t)| format!("{id}:{t}"))
            .collect();
        resp(200, &list.join(","))
    });

    let d = Rc::clone(&db);
    r.route("POST", "/todos", move |req, _| {
        let title = req.body.trim();
        if title.is_empty() {
            return resp(400, "title is required");
        }
        let mut db = d.borrow_mut();
        let id = db.next_id;
        db.next_id += 1;
        db.items.push((id, title.to_string()));
        resp(201, &id.to_string())
    });

    let d = Rc::clone(&db);
    r.route("GET", "/todos/:id", move |_, p| {
        let Ok(id) = p["id"].parse::<u32>() else {
            return resp(400, "id must be a number");
        };
        match d.borrow().items.iter().find(|(i, _)| *i == id) {
            Some((_, title)) => resp(200, title),
            None => resp(404, "no such todo"),
        }
    });

    // exercise
    let d = Rc::clone(&db);
    r.route("DELETE", "/todos/:id", move |_, p| {
        let Ok(id) = p["id"].parse::<u32>() else {
            return resp(400, "id must be a number");
        };
        let mut db = d.borrow_mut();
        let before = db.items.len();
        db.items.retain(|(i, _)| *i != id);
        if db.items.len() < before {
            resp(204, "")
        } else {
            resp(404, "no such todo")
        }
    });

    r.route("GET", "/health", |_, _| resp(200, "ok"));
    r
}

fn main() {
    let api = app();
    let calls = [
        Req::new("POST", "/todos", "buy milk"),
        Req::new("POST", "/todos", "call mum"),
        Req::new("GET", "/todos", ""),
        Req::new("GET", "/todos/2", ""),
        Req::new("GET", "/todos/abc", ""),
        Req::new("DELETE", "/todos/1", ""),
        Req::new("GET", "/todos?done=false", ""),
        Req::new("PUT", "/todos/2", "x"),
        Req::new("GET", "/users", ""),
    ];
    for c in &calls {
        let r = api.handle(c);
        println!("{} {} -> {} {:?}", c.method, c.path, r.status, r.body);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_matching() {
        assert_eq!(match_path("/todos", "/todos/"), Some(Params::new()));
        assert_eq!(match_path("/todos/:id", "/todos/9").unwrap()["id"], "9");
        assert_eq!(match_path("/a/:x/b/:y", "/a/1/b/2").unwrap().len(), 2);
        assert!(match_path("/todos/:id", "/todos").is_none());
        assert!(match_path("/todos/:id", "/todos/1/extra").is_none());
        assert!(match_path("/todos", "/users").is_none());
    }

    #[test]
    fn create_list_read() {
        let api = app();
        assert_eq!(api.handle(&Req::new("POST", "/todos", "a")), resp(201, "1"));
        assert_eq!(api.handle(&Req::new("POST", "/todos", "b")), resp(201, "2"));
        assert_eq!(api.handle(&Req::new("GET", "/todos", "")).body, "1:a,2:b");
        assert_eq!(api.handle(&Req::new("GET", "/todos/2", "")), resp(200, "b"));
    }

    #[test]
    fn errors_have_the_right_status() {
        let api = app();
        assert_eq!(api.handle(&Req::new("POST", "/todos", "  ")).status, 400);
        assert_eq!(api.handle(&Req::new("GET", "/todos/x", "")).status, 400);
        assert_eq!(api.handle(&Req::new("GET", "/todos/99", "")).status, 404);
        assert_eq!(api.handle(&Req::new("GET", "/nope", "")).status, 404);
        assert_eq!(api.handle(&Req::new("PUT", "/todos/1", "")).status, 405);
    }

    #[test]
    fn delete_removes_once() {
        let api = app();
        api.handle(&Req::new("POST", "/todos", "a"));
        assert_eq!(api.handle(&Req::new("DELETE", "/todos/1", "")).status, 204);
        assert_eq!(api.handle(&Req::new("DELETE", "/todos/1", "")).status, 404);
        assert_eq!(api.handle(&Req::new("GET", "/todos", "")).body, "");
    }
}
