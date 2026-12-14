# Writing a declarative proc-macro expander

This guide follows a few calls from the user's Rust code to the facts the editor can use.
For individual operations, see the [language reference](language-reference.md).
If you maintain an existing bundle, see [Updating older rules](expanders.md#updating-older-rules).

Start with a question someone can ask in an editor. For `#[derive(thiserror::Error)]`, one such question is whether an I/O error can convert to the caller’s error. The macro author has put the answer on a field.

```rust
#[derive(Debug, thiserror::Error)]
enum LoadError {
    #[error("read failed")]
    Io(#[from] std::io::Error),
    #[error("bad text")]
    Text(#[source] std::str::Utf8Error),
}
```

An expander can emit an ordinary `impl From<std::io::Error> for LoadError`. The editor's existing trait lookup can then use the impl. The second variant gets no conversion. The expander only needs to describe the difference that changes that answer. [Complete rule](../expanders/th/thiserror-impl/1.0.69/error.rge) · [Cargo caller](../upstream/th/thiserror-impl/1.0.69/lib.rs)

## Follow the field through a rule

The following arm covers the single-field case above. It goes inside `macro_rules! Error { … }`.

```rust
derive() ($d:struct_or_enum) => {
    ${for f in d.all_fields
      let [_] = f.parent.fields
      let [_] = f.attrs(#[from])
      {
          impl ${d.impl_generics} ::core::convert::From<${f.ty}>
              for ${d.ty} ${d.where_clause} {
              fn from(_: ${f.ty}) -> Self { unimplemented!() }
          }
      }}
};
```

1. `$d:struct_or_enum` binds the declaration as parsed Rust. `d.all_fields` visits the direct fields of a struct or the fields of each enum variant. For this input it visits the I/O field and the text field.
2. `f.parent.fields` selects the fields of that particular variant. `let [_]` keeps the row only if the list has exactly one element. The underscore discards the value.
3. `f.attrs(#[from])` tries the complete attribute pattern on the field. There is one match for the I/O field and zero for the text field. Only the first row reaches the template.
4. `${f.ty}` copies the original type tokens. `${d.ty}` gives `LoadError` here and would include its arguments for a generic enum. `${d.impl_generics}` drops parameter defaults. `${d.where_clause}` keeps any written bounds.
5. The editor gets the return type from the generated function’s signature. `unimplemented!()` can fill the body when the rule only needs to describe that signature. See [Describe a result by its type](#describe-a-result-by-its-type) for function-like rules.

The registry rule also recognizes a source wrapped in `Option`. It matches `f.ty.last_segment` against the token pattern for `Option<Inner>` and binds `Inner` as the conversion source. A differently spelled type alias keeps its written type. [Type match and fallback](../expanders/th/thiserror-impl/1.0.69/error.rge)

Sometimes an impl introduces another type. Once an `Index` rule has chosen
the field to delegate to, it can add the index type and a bound on that field.

```rust
impl ${s.impl_generics(__Idx)} ::core::ops::Index<__Idx> for ${s.ty}
${s.where_clause(${field.ty}: ::core::ops::Index<__Idx>)} {
    type Output = <${field.ty} as ::core::ops::Index<__Idx>>::Output;
    fn index(&self, idx: __Idx) -> &Self::Output { unimplemented!() }
}
```

For `struct Rows<T = u8>(Vec<T>) where T: Send;`, this gives
`impl<T, __Idx>` and `Rows<T>`. The new bound on `Vec<T>` and the caller's
`T: Send` appear together in the same `where` clause.
[Complete rule](../expanders/de/derive_more-impl/2.1.1/index.rge)

## Choose what the expansion changes

For a single export, write `macro_rules! Export { ... }`. Use the export name from
`bundle.toml`, even if the caller imports it under an alias. Several exports can
[share one rule](language-reference.md#sharing-a-rule-between-exports).
Every arm must compile.
At a call, the first arm that matches the whole input wins. An empty template or a failed
operation in that arm never sends the call to the next arm.

| Arm | Input | Result |
| --- | --- | --- |
| `(pattern) => { tokens };` | Arguments of a function-like macro | Rust in the call's position |
| `(pattern) => opaque(Type);` | The same arguments | An expression or statement described by its type |
| `(pattern) => unknown;` | The same arguments | A recognized call with no result type |
| `derive() (owner) => { items };` | The declaration with its visible attributes | Additional items alongside the declaration |
| `attr(arguments) (owner) => …;` | The arguments and the item after consuming this attribute | A decision about the written item |

Any of these arms can include `reads { … }` before the final semicolon.

### Decide what happens to an annotated item

Suppose `#[observe(add Trace)]` on a function introduces a helper type. The function
should still have its original body, and the next attribute still needs to see it.

```rust
macro_rules! observe {
    attr($mode:tokens) ($f:fn_item) => match mode {
        (add $name:ident) => keep { struct $name; };
        (disabled) => remove;
        _ => keep;
    };
}
```

The `match` chooses once for the whole call. For `add Trace` the editor gets both the
function and `struct Trace;`. A later attribute can still replace or remove the function.
The extra type remains in either case. For a rule that chooses between replacement,
removal and adding an impl based on named options, see
[Announce](../expanders/an/announce-macros/0.3.1/announce.rge).

| Write | Effect on the written item | What the template emits |
| --- | --- | --- |
| `keep` | Keep it and continue with later attributes | Nothing |
| `keep { … }` | Keep it and continue | Siblings only |
| `{ … }` | Replace it if the output is accepted | The replacement items |
| `remove` | Delete it and stop | Nothing |

Use `keep` to preserve the body and its local scope. Even `=> { $f }` is a replacement.
Putting `$f` inside a `keep` template would produce a second copy. A replacement can
copy remaining attributes with `${f.outer_attrs}` if the generated item needs them.

An empty attribute replacement written as `=> {}` is a rule error. If a nonempty
template computes no tokens, the written item survives. The same applies when a
replacement is rejected, for example if it generates a struct in an impl. Later
attributes can still run. Only `remove` requests deletion.

## Describe a result by its type

Prefer `opaque(Type)` when a function-like rule only needs to tell the editor the result type.

```rust
macro_rules! raw_sql {
    (Sqlite, $sql:literal) => opaque(::sea_orm::Statement)
        reads { note($sql, raw_sql); };
}
```

With this rule, `let statement = raw_sql!(Sqlite, "SELECT id FROM notes");` infers `Statement`
without an annotation on the binding. The `reads` clause still attaches the bundle's
`raw_sql` description to the query string. [Complete rule](../expanders/se/sea-orm-macros/2.0.4/raw_sql.rge) · [Cargo caller](../upstream/se/sea-orm-macros/2.0.4/lib.rs)

An `unimplemented!()` stub can make the caller infer `!`. For example, the block
`{ let value: Statement = unimplemented!(); value }` never reaches its final expression.

The type can use captures, as in `($t:ty) => opaque(Vec<$t>);`. Use `opaque(_)` when the
surrounding Rust should infer the type. Without a type constraint, the result stays unknown.

`opaque(Type)` is the whole result of a function-like arm. Inside a template such as
`() => { opaque() };`, `opaque()` is an ordinary Rust call.

## Select parts of a declaration

The owner pattern decides which details the rule can inspect. `$f:item` captures an item
as Rust tokens. `$f:fn_item` also exposes its name, parameters and body. A parsed owner
occupies the whole owner pattern. See the [list of owner patterns and properties](language-reference.md#rust-declarations).

Suppose a derive generates a constructor that accepts every field except those marked
`#[init(skip)]`. Both the parameter list and the initializer need the same fields.

```rust
macro_rules! Init {
    derive() ($s:named_struct) => {
        ${let inputs = select {
              for f in s.fields
              when none f.options(init, (skip))
              yield f
          } {
              impl ${s.impl_generics} ${s.ty} ${s.where_clause} {
                  pub fn new(${for f in inputs sep(,) { ${f.name}: ${f.ty} }}) -> Self {
                      Self {
                          ${for f in inputs { ${f.name}, }}
                          ..Self::default()
                      }
                  }
              }
          }}
    };
}
```

For `#[derive(Default, Init)] struct Job { id: u32, #[init(skip)] ready: bool }`
the method takes one parameter, `id: u32`. The example assumes the macro fills
omitted fields from `Self::default()`.

- `for f in s.fields` visits active fields in source order. The caller's configuration
  determines which fields and conditional attributes are visible.
- `when none` keeps a field if the selector finds no `skip` option. `yield f`
  keeps the field itself, so later loops can still ask for its name and type.
- `sep(,)` inserts a comma between nonempty results. The second loop writes
  a trailing comma on each field so the struct update can follow it.

Use `let [key] = select { … }` when the derive requires exactly one selected field.
If the count differs, the block skips that input. To decide whether to generate a whole impl, put
the count outside the impl template. A filter inside a method loop would only
suppress individual methods.

## Read an argument that disappears

The Rust returned by a macro can leave out a meaningful name from its input. An optional `reads { ... }` describes such names. For instance, a tracing option can refer to a parameter even though the macro leaves the function signature as written.

```rust
attr(skip($($p:ident),* $(,)?) $(, $rest:tokens)?) ($f:fn_item) => keep
    reads { $(parameter($p);)* };
```

For `#[instrument(skip(id, size))]`, the repeat emits `parameter(id);` and
`parameter(size);`. `keep` leaves the function available for parameter lookup.
The [tracing rule](../expanders/tr/tracing-attributes/0.1.31/instrument.rge) also
accepts `skip` among other options and adds help to the option name.

A read runs with the original arm captures. A binding created inside the output
or inside one branch stays local to it. The [read statements](language-reference.md#reads-and-notes)
cover parameters, expressions, types, paths in strings and where predicates in strings.

For `#[serde(rename = "codec", with = "codec")]`, only the second string names a Rust module. A rule selects `with = $p:literal` and emits a single module-path read. Plain and raw strings with direct byte ranges are supported. Escaped strings requiring a decoded-to-source map are left alone. [Serde rule](../expanders/se/serde_derive/1.0.228/serialize.rge)

For an expression call, `($v:expr) => unknown reads { expr($v); };` exposes a bind argument without a promised result type. While typing `bind!(request.)`, the server can test one temporary member name to recognize the argument. It removes that name before asking for completions and keeps the call’s result unknown. This applies inside a selected expression and cannot publish declarations.

When an attribute keeps a function, an expression read can use its parameters,
`self` and generics. Locals introduced in the body are visible inside the body only.
If a later attribute removes the function, the editor drops reads that need its body.

## Explain an option at the cursor

A bundle can define named Markdown descriptions in its manifest. A rule chooses which written
token receives a description. Here is a different `observe` rule that explains a level option.

```toml
[descriptions]
level = "Selects the level used to record this operation."
```

```rust
macro_rules! observe {
    attr($args:tokens) ($f:fn_item) => keep reads {
        ${for opt in args.entries((level = $v:ident)) {
            note(${opt.head}, level, ::example::Level);
            expr(::example::Level::${opt.v});
        }}
    };
}
```

For `#[observe(level = Debug)]`, `$args:tokens` captures the whole argument list.
`entries` gives the rule a record with two useful parts. `opt.head` points to the
written `level` token. `opt.v` points to `Debug`.

The note supplies hover text on `level` and a Go to Definition target. The
expression read gives `Debug` the context of a Rust path. Only the final segment
was written by the caller. If the path cannot be resolved, the hover text on
`level` still works.

In `test_cases.toml`, that call has `reads = ["expr Debug"]` and `notes = ["level level"]`.
The checker compares the caller's spelling. The generated prefix `::example::Level::`
helps resolve the name but has no written occurrence in the input.

While the user types `level = Debug, @`, the rule can already describe `level` and
`Debug`. It cannot know whether the unfinished part contains another option.
See [incomplete input](language-reference.md#incomplete-input) for how that affects
choices and generated Rust.

To run this rule against a caller, add a [bundle and test cases](expanders.md#write-test-cases).
