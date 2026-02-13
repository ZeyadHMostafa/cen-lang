# Cendl

A proof-of-concept implementation of the Cendl syntax, a data-interchange format similar to JSON or XML. This project uses Tree-sitter for parsing and Rust for the CLI tool.

## Prerequisites

* Rust (latest stable)
* Node.js and pnpm (for Tree-sitter development)
* Tree-sitter CLI (npm install -g tree-sitter-cli)
* C compiler (for building the Tree-sitter grammar)

## Setup

1. Clone the repository.
2. Generate the parser:
   ```bash
   cd grammars/tree-sitter-cendl/
   tree-sitter generate --abi 15
   cd ../..
   ```
3. Build the CLI tool:
   ```bash
   cargo build
   ```

## Development Commands

### Grammar
To update the grammar after modifying grammar.js:
```bash
cd grammars/tree-sitter-cendl/
tree-sitter generate
tree-sitter build
```

### Testing Syntax
To visualize the Concrete Syntax Tree (CST) or syntax highlighting for a file:
```bash
tree-sitter parse examples/test1.cendl
tree-sitter highlight examples/test1.cendl
```

### Running the CLI
The current CLI implementation is a proof of concept that runs on a single file.
Some of the features may not have been implemented fuly, but a correctly formatted file
should produce a proper struct tree in rust.

```bash
cargo run <file-name>
```

## Key Files

### Grammar & Syntax
* **`grammars/tree-sitter-cendl/grammar.js`**: The primary language definition; defines the rules for tokens and structures.
* **`grammars/tree-sitter-cendl/queries/highlights.scm`**: Mapping of syntax nodes to color scopes for editors.
* **`grammars/tree-sitter-cendl/src/scanner.c`**: Custom C logic for complex parsing (e.g., matching custom string delimiters).

### Logic & Implementation
* **`packages/cenlang-cli/src/main.rs`**: Entry point; handles CLI arguments and initializes the parser.
* **`packages/cenlang-cli/src/cendl/mod.rs`**: The `DocParser` logic; transforms the Tree-sitter CST into Rust data structures.

### Reference
* **`examples/`**: Sample `.cendl` files demonstrating valid syntax.
* **`references/cen-markup.md`**: Specification and design goals for the language.

## Syntax Overview
Cendl supports various data structures including:
* Key-value pairs (key:value)
* Parenthetical groupings for sequences
* Tagged blocks ([Tag data Tag])
* Raw strings with custom delimiters ([id" content "id])
* Single-sided tags ([!Tag()!])
* Comments ([? comment ?])

## TODO:
- add escape characters
- separate arrays and dictionaries
- allow conersion to json through serde