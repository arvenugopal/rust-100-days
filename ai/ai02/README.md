# AI 02: Rust and Python Together

**Goal:** call Rust functions from Python, so you can keep Python for exploring and use Rust for the parts that must be fast or safe.

## Words to know
- **Extension module:** a compiled library that Python can `import` like a normal module. NumPy, pandas, tokenizers and polars are all built this way.
- **PyO3:** a Rust crate for writing Python extension modules (and for calling Python from Rust).
- **maturin:** a build tool that compiles a PyO3 crate and installs it into your Python environment, or packages it as a wheel (`.whl`) for `pip install`.
- **Virtual environment (venv):** a private Python install for one project, so packages don't clash.
- **GIL:** Python's global interpreter lock. Only one thread runs Python code at a time; Rust code can release it while doing long work.

## Theory
**Three ways to combine Rust and Python**, from simplest to most powerful:

1. **Files or pipes.** Python writes input, runs a Rust program, and reads its output (`subprocess.run`). No extra crates; good for batch jobs. Lesson 12 uses this to check Rust's numbers against Python.
2. **A Python extension module with PyO3.** Python calls Rust functions directly, in the same process, passing lists, strings and dicts. This lesson builds one.
3. **Embedding Python in Rust.** A Rust program starts a Python interpreter and calls Python libraries. PyO3 also does this; it's useful when Rust is the main program.

**How a PyO3 function looks**

```rust
use pyo3::prelude::*;

#[pyfunction]                              // make this callable from Python
fn dot(a: Vec<f64>, b: Vec<f64>) -> PyResult<f64> {
    dot_product(&a, &b).map_err(pyo3::exceptions::PyValueError::new_err)
}

#[pymodule]                                // the module: `import textkit`
fn textkit(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(dot, m)?)?;
    Ok(())
}
```

- PyO3 converts types for you: a Python `list` of floats becomes a `Vec<f64>`, `str` becomes `&str` or `String`, `dict` becomes a `HashMap` or `BTreeMap`, and back again.
- `PyResult<T>` is `Result<T, PyErr>`. Returning `Err` raises a Python exception, so a Rust error turns into a normal `ValueError` in Python.
- Keep the logic in plain Rust functions (`dot_product`) and make the `#[pyfunction]` a thin wrapper. Then `cargo test` tests the logic without Python.
- **Crossing the boundary costs time.** Converting a Python list to a `Vec` copies every item. Send big chunks of work per call (a whole list of sentences), not one tiny call per word. Real projects use NumPy arrays (the `numpy` crate for PyO3) to share memory without copying.

**Why this crate lives in its own folder.** The rest of this repo uses the standard library only. `pybridge/` is a separate Cargo project with its own `[workspace]` table, so the main workspace and the single-file lessons never download PyO3.

## Code
- `main.rs` (std only, built like every other lesson) holds the plain Rust logic: `tokenize_words`, `dot_product` and `count_words`, with tests. This is the part you'd write first.
- `pybridge/` is the real extension module, `textkit`:
  - `Cargo.toml` asks for a `cdylib` (a shared library Python can load) and the `pyo3` crate.
  - `pyproject.toml` tells `pip` and `maturin` how to build it.
  - `src/lib.rs` has the same logic plus the `#[pyfunction]` wrappers and the `#[pymodule]`.
  - `test_textkit.py` imports the module from Python and checks every function, including the error case.

## Build and call it from Python
You need Rust and Python 3.9 or newer.

```bash
cd ai/ai02/pybridge
python3 -m venv .venv
source .venv/bin/activate          # Windows: .venv\Scripts\activate
pip install maturin
maturin develop                    # compile and install into this venv
python test_textkit.py
python -c "import textkit; print(textkit.tokenize('Rust and Python!'))"
cargo test                         # the Rust-side tests
maturin build --release            # a wheel in target/wheels/ to share
```

CI builds the module and runs `test_textkit.py` in its own job.

## Exercise
1. In `main.rs`, write `count_words(texts: &[&str]) -> BTreeMap<String, usize>` using `tokenize_words`. `BTreeMap` keeps keys sorted, so the output is the same every run.
2. In `pybridge/src/lib.rs`, add a `#[pyfunction] fn top_words(texts: Vec<String>, n: usize) -> Vec<(String, usize)>` that returns the `n` most common words, register it in the module, and add a check to `test_textkit.py`. A Rust tuple becomes a Python tuple.

## Run it
```bash
cd ai/ai02
rustc --edition 2021 --test main.rs -o /tmp/ai02_test && /tmp/ai02_test
rustc --edition 2021 main.rs -o /tmp/ai02 && /tmp/ai02
```
