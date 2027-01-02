"""Call the Rust module from Python. Run after `maturin develop`."""
import textkit

assert textkit.tokenize("Great food, isn't it?") == ["great", "food", "isn't", "it"]
assert textkit.dot([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]) == 32.0
assert textkit.count_words(["good food", "good view"]) == {"food": 1, "good": 2, "view": 1}

try:
    textkit.dot([1.0], [1.0, 2.0])
except ValueError as err:
    assert "length mismatch" in str(err)
else:
    raise AssertionError("expected ValueError")

print("textkit works from Python:", textkit.tokenize("Rust and Python, together!"))
