// Day 099: Observability metrics
// Counters only go up, gauges go up and down, histograms count values in
// buckets. Everything is labelled and exported in Prometheus text format.
use std::collections::BTreeMap;

type Labels = Vec<(String, String)>;

fn labels(pairs: &[(&str, &str)]) -> Labels {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn label_text(l: &Labels) -> String {
    if l.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = l
        .iter()
        .map(|(k, v)| format!("{k}=\"{}\"", v.replace('"', "\\\"")))
        .collect();
    format!("{{{}}}", parts.join(","))
}

#[derive(Debug, Clone)]
pub struct Histogram {
    pub bounds: Vec<f64>,
    pub buckets: Vec<u64>, // cumulative: buckets[i] counts values <= bounds[i]
    pub sum: f64,
    pub count: u64,
}

impl Histogram {
    pub fn new(bounds: &[f64]) -> Self {
        Histogram {
            bounds: bounds.to_vec(),
            buckets: vec![0; bounds.len()],
            sum: 0.0,
            count: 0,
        }
    }

    pub fn observe(&mut self, v: f64) {
        for (b, n) in self.bounds.iter().zip(self.buckets.iter_mut()) {
            if v <= *b {
                *n += 1;
            }
        }
        self.sum += v;
        self.count += 1;
    }

    /// Upper bound of the first bucket that holds the p-th percentile.
    pub fn percentile(&self, p: f64) -> Option<f64> {
        if self.count == 0 {
            return None;
        }
        let rank = (p / 100.0 * self.count as f64).ceil().max(1.0) as u64;
        Some(
            self.bounds
                .iter()
                .zip(&self.buckets)
                .find(|(_, n)| **n >= rank)
                .map(|(b, _)| *b)
                .unwrap_or(f64::INFINITY),
        )
    }
}

#[derive(Default)]
pub struct Registry {
    help: BTreeMap<String, (String, &'static str)>,
    counters: BTreeMap<(String, Labels), f64>,
    gauges: BTreeMap<(String, Labels), f64>,
    histograms: BTreeMap<String, Histogram>,
}

impl Registry {
    pub fn describe(&mut self, name: &str, kind: &'static str, help: &str) {
        self.help.insert(name.to_string(), (help.to_string(), kind));
    }
    pub fn inc(&mut self, name: &str, l: &[(&str, &str)]) {
        *self
            .counters
            .entry((name.to_string(), labels(l)))
            .or_insert(0.0) += 1.0;
    }
    pub fn set(&mut self, name: &str, l: &[(&str, &str)], v: f64) {
        self.gauges.insert((name.to_string(), labels(l)), v);
    }
    pub fn observe(&mut self, name: &str, bounds: &[f64], v: f64) {
        self.histograms
            .entry(name.to_string())
            .or_insert_with(|| Histogram::new(bounds))
            .observe(v);
    }
    pub fn counter(&self, name: &str, l: &[(&str, &str)]) -> f64 {
        self.counters
            .get(&(name.to_string(), labels(l)))
            .copied()
            .unwrap_or(0.0)
    }
    pub fn histogram(&self, name: &str) -> Option<&Histogram> {
        self.histograms.get(name)
    }

    pub fn render(&self) -> String {
        let mut out = Vec::new();
        for (name, (help, kind)) in &self.help {
            out.push(format!("# HELP {name} {help}"));
            out.push(format!("# TYPE {name} {kind}"));
            for ((n, l), v) in self
                .counters
                .iter()
                .chain(&self.gauges)
                .filter(|((n, _), _)| n == name)
            {
                out.push(format!("{n}{} {v}", label_text(l)));
            }
            if let Some(h) = self.histograms.get(name) {
                for (b, c) in h.bounds.iter().zip(&h.buckets) {
                    out.push(format!("{name}_bucket{{le=\"{b}\"}} {c}"));
                }
                out.push(format!("{name}_bucket{{le=\"+Inf\"}} {}", h.count));
                out.push(format!("{name}_sum {}", h.sum));
                out.push(format!("{name}_count {}", h.count));
            }
        }
        out.join("\n")
    }
}

/// Exercise: nearest-rank percentile from raw samples.
pub fn percentile_exact(samples: &[f64], p: f64) -> Option<f64> {
    if samples.is_empty() {
        return None;
    }
    let mut s = samples.to_vec();
    s.sort_by(f64::total_cmp);
    let rank = (p / 100.0 * s.len() as f64).ceil().max(1.0) as usize;
    Some(s[rank.min(s.len()) - 1])
}

pub const LATENCY_BOUNDS: [f64; 5] = [50.0, 100.0, 250.0, 500.0, 1000.0];

fn main() {
    let mut m = Registry::default();
    m.describe(
        "tool_calls_total",
        "counter",
        "Tool calls by tool and result.",
    );
    m.describe("queue_length", "gauge", "Jobs waiting.");
    m.describe("request_ms", "histogram", "Request time in milliseconds.");

    for (tool, result) in [
        ("add", "ok"),
        ("add", "ok"),
        ("word_count", "ok"),
        ("add", "error"),
        ("search", "ok"),
    ] {
        m.inc("tool_calls_total", &[("tool", tool), ("result", result)]);
    }
    m.set("queue_length", &[], 3.0);
    let samples = [
        12.0, 30.0, 45.0, 60.0, 75.0, 80.0, 95.0, 120.0, 300.0, 900.0,
    ];
    for s in samples {
        m.observe("request_ms", &LATENCY_BOUNDS, s);
    }
    println!("{}\n", m.render());

    let h = m.histogram("request_ms").unwrap();
    for p in [50.0, 95.0] {
        println!(
            "p{p}: bucket estimate <= {:?} ms, exact {:?} ms",
            h.percentile(p),
            percentile_exact(&samples, p)
        );
    }
    let errors = m.counter("tool_calls_total", &[("tool", "add"), ("result", "error")]);
    let total: f64 = ["ok", "error"]
        .iter()
        .map(|r| m.counter("tool_calls_total", &[("tool", "add"), ("result", r)]))
        .sum();
    println!("add error rate: {:.0}%", errors / total * 100.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_and_labels() {
        let mut m = Registry::default();
        m.inc("x_total", &[("k", "a")]);
        m.inc("x_total", &[("k", "a")]);
        m.inc("x_total", &[("k", "b")]);
        assert_eq!(m.counter("x_total", &[("k", "a")]), 2.0);
        assert_eq!(m.counter("x_total", &[("k", "zzz")]), 0.0);
    }

    #[test]
    fn histogram_buckets_are_cumulative() {
        let mut h = Histogram::new(&[10.0, 100.0]);
        for v in [5.0, 50.0, 500.0] {
            h.observe(v);
        }
        assert_eq!(h.buckets, vec![1, 2]);
        assert_eq!((h.count, h.sum), (3, 555.0));
        assert_eq!(h.percentile(50.0), Some(100.0));
        assert_eq!(h.percentile(99.0), Some(f64::INFINITY));
        assert_eq!(Histogram::new(&[1.0]).percentile(50.0), None);
    }

    #[test]
    fn prometheus_text() {
        let mut m = Registry::default();
        m.describe("jobs_total", "counter", "Jobs done.");
        m.inc("jobs_total", &[("kind", "email")]);
        m.describe("lat", "histogram", "Latency.");
        m.observe("lat", &[1.0], 0.5);
        let text = m.render();
        assert!(text.contains("# TYPE jobs_total counter\njobs_total{kind=\"email\"} 1"));
        assert!(text.contains(
            "lat_bucket{le=\"1\"} 1\nlat_bucket{le=\"+Inf\"} 1\nlat_sum 0.5\nlat_count 1"
        ));
    }

    #[test]
    fn nearest_rank() {
        let s = [15.0, 20.0, 35.0, 40.0, 50.0];
        assert_eq!(percentile_exact(&s, 30.0), Some(20.0));
        assert_eq!(percentile_exact(&s, 50.0), Some(35.0));
        assert_eq!(percentile_exact(&s, 100.0), Some(50.0));
        assert_eq!(percentile_exact(&[], 50.0), None);
    }
}
