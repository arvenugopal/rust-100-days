# 100 Days of Rust: Curriculum

Each day links to its folder: theory, exercise and tested code. All 100 days have full lessons.

Lessons marked ★ are **bonus lessons** that fill in basics, placed next to the day they belong to. After Day 100 comes the **Rust for AI** track (14 lessons). In total: 100 days + 8 bonus lessons + 14 AI lessons = 122 lessons, every one with tests.

## Phase 1: Basics (Days 1–20)
- [Day 001](days/day001): Hello Rust & Cargo
  - ★ [Day 001b](days/day001b) (bonus): From Source File to Running Program
  - ★ [Day 001c](days/day001c) (bonus): Reading Compiler Errors
- [Day 002](days/day002): Variables & Mutability
- [Day 003](days/day003): Shadowing & Constants
- [Day 004](days/day004): Scalar Types
  - ★ [Day 004b](days/day004b) (bonus): Numbers and Their Limits
- [Day 005](days/day005): Tuples & Arrays
- [Day 006](days/day006): Functions & Return Values
- [Day 007](days/day007): If/Else Expressions
- [Day 008](days/day008): Loops (loop, while, for)
- [Day 009](days/day009): Ownership Basics
  - ★ [Day 009b](days/day009b) (bonus): Memory: the Stack and the Heap
- [Day 010](days/day010): Move Semantics
- [Day 011](days/day011): Borrowing (&T)
- [Day 012](days/day012): Mutable Borrowing (&mut T)
- [Day 013](days/day013): String Slices (&str)
- [Day 014](days/day014): Array & Vec Slices
- [Day 015](days/day015): Structs & Fields
- [Day 016](days/day016): Tuple Structs & Unit Structs
- [Day 017](days/day017): Methods & impl Blocks
- [Day 018](days/day018): Associated Functions
- [Day 019](days/day019): Enums & Variants
- [Day 020](days/day020): Match & Exhaustiveness

## Phase 2: Core Rust (Days 21–45)
- [Day 021](days/day021): Option<T> & Some/None
- [Day 022](days/day022): if let & while let
- [Day 023](days/day023): Modules & Visibility
- [Day 024](days/day024): Paths & use
- [Day 025](days/day025): Result<T, E>
- [Day 026](days/day026): The ? Operator
- [Day 027](days/day027): Custom Error Enums
- [Day 028](days/day028): Vectors (Vec<T>)
- [Day 029](days/day029): Strings (String vs &str)
  - ★ [Day 029b](days/day029b) (bonus): Unicode: Bytes, Chars and What People See
- [Day 030](days/day030): HashMap<K, V>
- [Day 031](days/day031): HashSet<T>
- [Day 032](days/day032): Generics in Functions
- [Day 033](days/day033): Generics in Structs
- [Day 034](days/day034): Traits & Implementations
- [Day 035](days/day035): Default Trait Methods
- [Day 036](days/day036): Trait Bounds & where
- [Day 037](days/day037): Lifetimes Basics
- [Day 038](days/day038): Lifetimes in Structs
- [Day 039](days/day039): Closures & Fn Traits
- [Day 040](days/day040): Iterators & next()
- [Day 041](days/day041): map & filter
- [Day 042](days/day042): fold & collect
- [Day 043](days/day043): Unit Tests (#[test])
- [Day 044](days/day044): Test Assertions & should_panic
- [Day 045](days/day045): Doc Tests

## Phase 3: Systems Rust (Days 46–60)
- [Day 046](days/day046): Smart Pointers: Box<T>
- [Day 047](days/day047): Rc<T> Reference Counting
- [Day 048](days/day048): RefCell<T> Interior Mutability
- [Day 049](days/day049): Arc<T> Thread-Safe Sharing
- [Day 050](days/day050): Mutex<T> & Locks
- [Day 051](days/day051): Spawning Threads
- [Day 052](days/day052): Message Passing (mpsc)
- [Day 053](days/day053): File Reading & Writing
- [Day 054](days/day054): Command-Line Args
  - ★ [Day 054b](days/day054b) (bonus): Mini App: a Grade Report Tool
- [Day 055](days/day055): Environment Variables
- [Day 056](days/day056): JSON Parsing Basics
- [Day 057](days/day057): JSON Serialization
- [Day 058](days/day058): Builder Pattern
- [Day 059](days/day059): State Machine Pattern
- [Day 060](days/day060): Newtype Pattern
  - ★ [Day 060b](days/day060b) (bonus): Macros with macro_rules!
  - ★ [Day 060c](days/day060c) (bonus): Unsafe Code and Safe Wrappers

## Phase 4: Async & Services (Days 61–70)
- [Day 061](days/day061): Async/Await Concepts
- [Day 062](days/day062): Futures & Polling
- [Day 063](days/day063): Async Channels
- [Day 064](days/day064): Timeouts & Cancellation
- [Day 065](days/day065): Structured Logging
- [Day 066](days/day066): HTTP Client Concepts
- [Day 067](days/day067): REST API Routing
- [Day 068](days/day068): Middleware & Auth
- [Day 069](days/day069): Rate Limiting
- [Day 070](days/day070): Retry with Backoff

## Phase 5: AI Agent Building Blocks (Days 71–80)
- [Day 071](days/day071): Prompt Templates
- [Day 072](days/day072): Token Counting & Budgets
- [Day 073](days/day073): Tool Schema Definitions
- [Day 074](days/day074): Tool Registry
- [Day 075](days/day075): Deterministic Mock LLM
- [Day 076](days/day076): Agent Step Loop
- [Day 077](days/day077): Max-Step Guards
- [Day 078](days/day078): Prompt Injection Defense
- [Day 079](days/day079): Secret Redaction
- [Day 080](days/day080): Audit Log Hashing

## Phase 6: MCP Servers (Days 81–85)
- [Day 081](days/day081): MCP JSON-RPC Init
- [Day 082](days/day082): MCP tools/list
- [Day 083](days/day083): MCP tools/call
- [Day 084](days/day084): MCP Schema Validation
- [Day 085](days/day085): MCP Error Codes

## Phase 7: RAG (Days 86–92)
- [Day 086](days/day086): Document Chunking
- [Day 087](days/day087): Stopword Filtering
- [Day 088](days/day088): Term Frequency
- [Day 089](days/day089): Cosine / Overlap Scoring
- [Day 090](days/day090): Top-K Retrieval
- [Day 091](days/day091): Grounded Prompting
- [Day 092](days/day092): Citation Formatting

## Phase 8: Multi-Agent & Ops (Days 93–100)
- [Day 093](days/day093): Planner Agent
- [Day 094](days/day094): Executor Agent
- [Day 095](days/day095): Reviewer Agent
- [Day 096](days/day096): Human Approval Gate
- [Day 097](days/day097): Rollback on Failure
- [Day 098](days/day098): Eval Harness
- [Day 099](days/day099): Observability Metrics
- [Day 100](days/day100): Day 100 Review & Capstone Prep

## Phase 9: Rust for AI (after Day 100)
Build a small text classifier from scratch: tokens, a neuron, matrices, gradient descent, a neural network, embeddings, checking against Python and measuring speed. Standard library only, except lesson 02's PyO3 bridge.
- [AI 01](ai/ai01): Why Rust for AI: Numbers, Vectors and the Plan
- [AI 02](ai/ai02): Rust and Python Together (PyO3)
- [AI 03](ai/ai03): Text to Tokens
- [AI 04](ai/ai04): Learning Word Weights
- [AI 05](ai/ai05): A Neuron
- [AI 06](ai/ai06): Activations
- [AI 07](ai/ai07): Tensors and Matrix Multiplication
- [AI 08](ai/ai08): Gradient Descent
- [AI 09](ai/ai09): A Neural Network in Rust
- [AI 10](ai/ai10): Batching and Padding
- [AI 11](ai/ai11): Embeddings and Masked Pooling
- [AI 12](ai/ai12): Checking Against Python
- [AI 13](ai/ai13): Measuring Speed
- [AI 14](ai/ai14): Putting It Together, Saving the Model, and Next Steps

## Capstones
- [`day85_ai_agent`](projects/day85_ai_agent): tool-calling agent loop
- [`day92_mcp_server`](projects/day92_mcp_server): MCP server over stdio
- [`day96_multi_agent_orchestrator`](projects/day96_multi_agent_orchestrator): planner, executor, reviewer with approval gate
- [`day100_rag_assistant`](projects/day100_rag_assistant): RAG retrieval with citations
