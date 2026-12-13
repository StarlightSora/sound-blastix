## Editing

You will need [`rustup`](https://rustup.rs/) and [Godot 4.8](https://godotengine.org/download/archive/4.8-stable/) (.NET build not required).

In the root directory, run `./buildrs-fast.sh` to build (this basically consolidates `cd rust && cargo fmt && cargo clippy && cargo build` to a shell script).
If this fails, try running `chmod +x buildrs-fast.sh && chmod +x buildrs-full.sh` and try again.
**If you are on Windows, you need to run this command through Git Bash.**

Go back to the root directory, then to `godot`, and open `project.godot` with Godot 4.8.

Whenever Rust code gets updated, you should run `./buildrs-fast.sh` again to update the dynamic library file linked to Godot.

## Guidelines

### General

Before opening a PR, make sure running `./buildrs-full.sh` succeeds and the game is functional.
In addition, resolve all errors and warnings emitted or else your PR will automatically be ineligible for merge until they are resolved.

*Note: `buildrs-full.sh` treats all warnings as errors and also runs `cargo test`. In CI, we run `buildrs-ci.sh`, which is similar to this but with verbose output.*

**Rust knowledge is not necessary for contribution!** You can just contribute to the GDScript side.
That said, you still need `rustup` so you can run `cargo build`.

**C# code is not accepted.** For game code, only GDScript and Rust are accepted.

PRs largely written by artificial intelligence are not accepted.

For code formatting, we use `cargo fmt` for Rust,
and [`gdtoolkit`](https://github.com/Scony/godot-gdscript-toolkit) for GDScript.
(TODO: subject to change; probably should migrate to [`gdscript-formatter`](https://github.com/GDQuest/GDScript-formatter))

This is *not strictly required* at the moment (especially for GDScript), but it is highly recommended.

You should read the Project Architecture section of the readme to get a feel
on what kind of code is preferrably written in GDScript or Rust.

### GDScript

#### Architecture

If what you are designing is data-heavy, prefer doing it in Rust instead.
If you do not know how to write Rust, this is OK, you can write it in GDScript and it can be ported to Rust later if deemed necessary.

#### Styling & Linting

Please follow the [GDScript Style Guidelines](https://docs.godotengine.org/en/stable/tutorials/scripting/gdscript/gdscript_styleguide.html).

Most importantly, abiding by naming rules is *required*:

- Function names are `snake_case` (i.e. `func my_function() -> void:`)
- Variable names are `snake_case` (i.e. `var my_variable: int = 42`)
- Class names are `PascalCase` (i.e. `class_name MyClass`, `func my_function(a: MyClass) -> void:`)
- Enum names are `PascalCase` (i.e. `enum MyEnum { ... }`)
- Enum *members* are `SCREAMING_SNAKE_CASE` (i.e. `enum MyEnum { MY_MEMBER, SOMETHING_ELSE, ... }`)
- Signal names are `snake_case` (i.e. `signal my_signal() -> void`)
- File names are `snake_case` (i.e. `res://my_folder/my_file.md`)
- Constants are `SCREAMING_SNAKE_CASE` (i.e. `const MY_CONST: int = 42`)
- Node names are `PascalCase` (i.e. `var camera := $MyNode3D/MyCamera3D`)

For file references, **use UID** (i.e.: `uid://eeo52ar1xcsx`), not path (i.e. `res://scenes/gameplay_classes/gameplay_main.tscn`).
UIDs are more resistant to filesystem refactors and file renaming.

**Avoid deleting `.gd`, `.uid`, `.scn`, `.tscn`, and other files that Godot imported to the game in your directory browser or CLI directly**.
Instead, use the FileSystem dock (bottom left of the Godot editor by default). This prevents dangling file references and messed up UIDs.

If a method you are writing has nullable fields, or returns a nullable, please write a doc comment for the function signature.
For example:

```gdscript
## (Node?, float) -> Resource?
func do_something(maybe_node: Node, some_float: float) -> Resource:
  if maybe_node:
    # do something
    return new_resource
  else:
    return null
```

Avoid untyped variables, parameters, and signals.

```gdscript
var a = 42 # Bad
var a: int = 42 # Good
var a := 42 # Also good

# Bad
func asdf(a, b):
  return a + b

# Good
func asdf(a: int, b: int) -> int:
  return a + b

signal my_signal # Bad
signal my_singal(my_parameter: int, my_other_parameter: Resource) # Good
```

### Rust

#### Architecture

Avoid designing frontends with Rust directly. Use GDScript instead for this purpose when in doubt.

#### Styling & Linting

Please follow the [Rust Style Guidelines](https://doc.rust-lang.org/beta/style-guide/index.html).
Most of these should be automatically addressed or raised as warnings by `cargo fmt` and `cargo clippy` (discussed in the next paragraph).

Use `cargo fmt` and `cargo clippy`.
Most of the popular IDEs run `cargo fmt` on save by default. If this is not the case, you usually can
turn this on via configuation. As for `cargo clippy`, it may be preferable to run this on demand instead.
The build script `buildrs-fast.sh` runs `cargo clippy` as well.

Note that running the `buildrs-fast.sh` script will execute both of these commands.
In general, it is recommended to run this script for building iteratively.

**If you disagree with a linter warning or error (the ones emitted by `cargo clippy`),
use the `#[expect(clippy::..., reason = "...")]` attribute to suppress it.**
For example:

```rust
#[expect(clippy::unwrap_used, reason = "this is a demonstration")]
let _: Option<i32> = None.unwrap();
```

Do not use `#[allow(...)]`, use `#[expect(...)]` instead.
In addition, avoid using this attribute without specifying `reason = "..."`.

Methods that can panic should be avoided. However, this is not always pragmatic or even possible,
especially when dealing with Godot bindings and compatibility layers. In these cases:

Do not use `.unwrap`, use `.expect` instead to explicitly document what assertion you are making.

**If you need to add a new dependency to Cargo.toml, please briefly explain the reason in the PR.**

### Songs

***NEVER*** include songs that you do not own the rights to redistribute!
For local testing, put songs and charts inside `songs/*` EXCEPT `songs/test_pack`.
For example, you can make `songs/local` and put `.sbc`/`.ksh`/`.kson` and `.ogg`/`.mp3` there.
It will not be added to your commits due to `.gitignore` rules.

Songs that *do* get included in `songs/test_pack` for legitimate reasons must be compatible with CC-BY-SA.
`.ogg` format is preferred, but `.mp3` and `.wav` are compatible as well.
Avoid `.wav` for song files as it generally takes up too much space.

