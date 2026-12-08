## Editing

You will need [`rustup`](https://rustup.rs/) and [Godot 4.7.2](https://godotengine.org/download/archive/4.7.2-stable/) (.NET build not required).

Go to the `rust` directory, then run `cargo build`.

Go back to the root directory, then to `godot`, and open `project.godot` with Godot 4.7.2.

Whenever Rust code gets updated, you should run `cargo build` in the `rust` directory again to update the dynamic library file linked to Godot.

## Guidelines

### General

Before opening a PR, make sure `cargo build` succeeds and the game is functional.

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

If what you are designing is data-heavy, prefer doing it in Rust instead.
If you do not know how to write Rust, this is OK, you can write it in GDScript and it can be ported to Rust later if deemed necessary.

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

Avoid untyped variables.

```gdscript
var a = 42 # Bad
var a: int = 42 # Good
var a := 42 # Also good
```

### Rust

Avoid designing frontends with Rust directly. Use GDScript instead for this purpose when in doubt.

Methods that can panic should be avoided. However, this is not always possible especially when dealing
with Godot bindings and compatibility layers. In these cases,
Avoid `.unwrap`, prefer `.expect` instead to explicitly document what assertion you are making.

If you need to add a new dependency to Cargo.toml, please briefly explain the reason in the PR.

### Songs

***NEVER*** include songs that you do not own the rights to redistribute!
For local testing, put songs and charts inside `songs/*` EXCEPT `songs/test_pack`.
For example, you can make `songs/local` and put `.sbc`/`.ksh`/`.kson` and `.ogg`/`.mp3` there.
It will not be added to your commits due to `.gitignore` rules.

Songs that *do* get included in `songs/test_pack` for legitimate reasons must be compatible with CC-BY-SA.
`.ogg` format is preferred, but `.mp3` and `.wav` are compatible as well.
Avoid `.wav` for song files as it generally takes up too much space.

