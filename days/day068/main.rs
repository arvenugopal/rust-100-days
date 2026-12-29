// Day 068: Middleware & auth
// Middleware wraps the handler: it can change the request, stop early (401 or
// 403), or change the response. Each concern is written once, for every route.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub struct User {
    pub name: String,
    pub roles: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Req {
    pub method: String,
    pub path: String,
    pub headers: HashMap<String, String>,
    pub user: Option<User>,
    pub request_id: Option<String>,
}

impl Req {
    pub fn new(method: &str, path: &str) -> Self {
        Req {
            method: method.into(),
            path: path.into(),
            ..Default::default()
        }
    }
    pub fn bearer(mut self, token: &str) -> Self {
        self.headers
            .insert("authorization".into(), format!("Bearer {token}"));
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resp {
    pub status: u16,
    pub body: String,
}

pub type Next<'a> = &'a dyn Fn(Req) -> Resp;
pub type Middleware = Box<dyn Fn(Req, Next) -> Resp>;

pub struct Chain {
    layers: Vec<Middleware>,
    handler: Box<dyn Fn(Req) -> Resp>,
}

impl Chain {
    pub fn new(handler: impl Fn(Req) -> Resp + 'static) -> Self {
        Chain {
            layers: Vec::new(),
            handler: Box::new(handler),
        }
    }
    pub fn with(mut self, m: impl Fn(Req, Next) -> Resp + 'static) -> Self {
        self.layers.push(Box::new(m));
        self
    }
    pub fn run(&self, req: Req) -> Resp {
        self.call(0, req)
    }
    fn call(&self, i: usize, req: Req) -> Resp {
        match self.layers.get(i) {
            Some(layer) => layer(req, &|r| self.call(i + 1, r)),
            None => (self.handler)(req),
        }
    }
}

pub fn request_id() -> impl Fn(Req, Next) -> Resp {
    let counter = RefCell::new(0);
    move |mut req, next| {
        *counter.borrow_mut() += 1;
        req.request_id = Some(format!("req-{}", counter.borrow()));
        next(req)
    }
}

pub fn logging(log: Rc<RefCell<Vec<String>>>) -> impl Fn(Req, Next) -> Resp {
    move |req, next| {
        let line = format!("{} {}", req.method, req.path);
        let resp = next(req);
        log.borrow_mut().push(format!("{line} -> {}", resp.status));
        resp
    }
}

pub fn auth(tokens: HashMap<String, User>) -> impl Fn(Req, Next) -> Resp {
    move |mut req, next| {
        if req.path == "/health" {
            return next(req); // public route
        }
        let token = req
            .headers
            .get("authorization")
            .and_then(|h| h.strip_prefix("Bearer "));
        match token.and_then(|t| tokens.get(t)) {
            Some(user) => {
                req.user = Some(user.clone());
                next(req)
            }
            None => Resp {
                status: 401,
                body: "missing or unknown token".into(),
            },
        }
    }
}

/// Exercise: DELETE needs the given role.
pub fn require_role(role: &'static str) -> impl Fn(Req, Next) -> Resp {
    move |req, next| {
        let allowed = req
            .user
            .as_ref()
            .is_some_and(|u| u.roles.iter().any(|r| r == role));
        if req.method == "DELETE" && !allowed {
            return Resp {
                status: 403,
                body: format!("{role} role needed"),
            };
        }
        next(req)
    }
}

pub fn handler(req: Req) -> Resp {
    let who = req.user.map(|u| u.name).unwrap_or_else(|| "guest".into());
    let id = req.request_id.unwrap_or_default();
    Resp {
        status: 200,
        body: format!("{} {} for {who} ({id})", req.method, req.path),
    }
}

pub fn build(log: Rc<RefCell<Vec<String>>>) -> Chain {
    let mut tokens = HashMap::new();
    tokens.insert(
        "t-asha".to_string(),
        User {
            name: "asha".into(),
            roles: vec!["admin".into()],
        },
    );
    tokens.insert(
        "t-ravi".to_string(),
        User {
            name: "ravi".into(),
            roles: vec![],
        },
    );
    Chain::new(handler)
        .with(logging(log)) // outermost: sees everything, even rejected calls
        .with(request_id())
        .with(auth(tokens))
        .with(require_role("admin"))
}

fn main() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let app = build(Rc::clone(&log));
    let calls = [
        Req::new("GET", "/todos").bearer("t-ravi"),
        Req::new("GET", "/todos"),
        Req::new("GET", "/todos").bearer("wrong"),
        Req::new("DELETE", "/todos/1").bearer("t-ravi"),
        Req::new("DELETE", "/todos/1").bearer("t-asha"),
        Req::new("GET", "/health"),
    ];
    for c in calls {
        let r = app.run(c);
        println!("{} {}", r.status, r.body);
    }
    println!("access log: {:?}", log.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> (Chain, Rc<RefCell<Vec<String>>>) {
        let log = Rc::new(RefCell::new(Vec::new()));
        (build(Rc::clone(&log)), log)
    }

    #[test]
    fn known_token_reaches_handler() {
        let (a, _) = app();
        let r = a.run(Req::new("GET", "/todos").bearer("t-ravi"));
        assert_eq!(
            r,
            Resp {
                status: 200,
                body: "GET /todos for ravi (req-1)".into()
            }
        );
    }

    #[test]
    fn missing_or_bad_token_is_401() {
        let (a, _) = app();
        assert_eq!(a.run(Req::new("GET", "/todos")).status, 401);
        assert_eq!(a.run(Req::new("GET", "/todos").bearer("nope")).status, 401);
        assert_eq!(a.run(Req::new("GET", "/health")).status, 200);
    }

    #[test]
    fn delete_needs_admin() {
        let (a, _) = app();
        assert_eq!(a.run(Req::new("DELETE", "/x").bearer("t-asha")).status, 200);
        assert_eq!(a.run(Req::new("DELETE", "/x").bearer("t-ravi")).status, 403);
        assert_eq!(a.run(Req::new("DELETE", "/x")).status, 401);
    }

    #[test]
    fn logging_sees_rejected_calls_and_ids_count_up() {
        let (a, log) = app();
        a.run(Req::new("GET", "/a"));
        let r = a.run(Req::new("GET", "/b").bearer("t-asha"));
        assert!(r.body.ends_with("(req-2)"));
        assert_eq!(*log.borrow(), vec!["GET /a -> 401", "GET /b -> 200"]);
    }
}
