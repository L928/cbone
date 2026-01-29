


# cbone - "cmake backbone"
A CMake Project Structure Analyzer.

A command line tool that analyzes CMake projects and renders beautiful ASCII dependency trees.
## Features

- 🔍 **Parse CMake elements**: `add_subdirectory`, `add_executable`, `add_library`, `target_link_libraries`
- 🌳 **Recursive analysis**: Automatically parses nested CMakeLists.txt files
- 🎨 **Beautiful ASCII trees**: Box-drawing characters with emojis for visual clarity
- 🏗️ **Modular architecture**: Separate modules for parsing, tree rendering, and CLI
- ⚡ **Fast and reliable**: Built with Rust, tested on real-world projects

## Installation

```bash
cargo install --path .
```

## Usage

```bash
cbone <path-to-cmake-project>
```

### Example Output

```
┌─ CMakeLists.txt
├─ 📁 src
│  ├─ 🎯 main_app (main.cpp)
│  └─ 📚 core (core.cpp)
├─ 📁 tests
│  └─ 🎯 unit_tests (test.cpp)
└─ 🔗 main_app → core
```

## Supported CMake Commands

- `add_subdirectory(<dir>)` - 📁 Shows subdirectories
- `add_executable(<name> <sources>...)` - 🎯 Shows executables
- `add_library(<name> <sources>...)` - 📚 Shows libraries  
- `target_link_libraries(<target> <deps>...)` - 🔗 Shows linking relationships

## Architecture

```
src/
├── cmake.rs     # CMake parsing and AST structures
├── tree.rs      # ASCII tree rendering
├── cli.rs       # Command line interface
└── main.rs      # Application entry point
```

## Testing

```bash
cargo test
```

18 tests covering parsing, tree rendering, and integration scenarios.

## Examples

Tested on real-world projects:
- **Snowflake project**: Multi-module C++ application
- **KDE Plasma**: Large-scale desktop environment project

## Future Plans

- Doxygen comment extraction (`#!`, `#V`, `#{...#}` syntax)
- JSON output format
- DOT file generation for Graphviz
- Dependency graph visualization

## References

- [Rust CLI Book](https://rust-cli.github.io/book/index.html)

## License

This project is licensed under the MIT License - see the [LICENSE.md](LICENSE.md) file for details.
