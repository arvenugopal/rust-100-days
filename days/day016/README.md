# Day 016: Tuple Structs & Unit Structs

**Goal:** stop mixing up values that happen to share a type.

## Theory
- A **tuple struct** names a tuple: `struct Port(u16);`. Read the field with `.0` or destructure: `let Port(n) = p;`.
- The **newtype pattern** wraps a primitive in its own type. `Port(22)` and `VlanId(22)` both hold a `u16`, but a function that takes `Port` rejects a `VlanId` at compile time. No runtime cost: the wrapper compiles away.
- Units are the classic case: `Celsius(27.0)` vs `Fahrenheit(80.6)`.
- A **unit struct** has no fields: `struct DryRun;`. It's used as a marker type, or later for trait implementations with no state.
- `#[derive(Clone, Copy)]` makes a small newtype copy like the number inside it.

## Code in `main.rs`
- `is_well_known(Port)` and `valid_vlan(VlanId)` each accept only their own type.
- `to_fahrenheit` and `to_celsius` convert between two tuple structs.
- `apply_change(change, DryRun)` takes a marker that says nothing will really be applied.

## Exercise
Write `to_fahrenheit(Celsius) -> Fahrenheit` and `to_celsius(Fahrenheit) -> Celsius`. Check that converting 27 °C there and back gives 27 again (compare floats with a tolerance).

## Run it
```bash
cd days/day016
rustc --edition 2021 --test main.rs -o /tmp/day016_test && /tmp/day016_test
rustc --edition 2021 main.rs -o /tmp/day016 && /tmp/day016
```
