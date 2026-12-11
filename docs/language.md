# Writing a declarative proc-macro expander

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

The following arm covers the single-field case above.

```rust
derive() ($d:struct_or_enum) => {
    ${for f in d.all_fields
      let [_] = f.parent.fields
      let [_] = f.attrs(#[from])
      {
          impl ${d.impl_generics} ::core::convert::From<${f.ty}>
              for ${d.name}${d.type_generics} ${d.where_clause} {
              fn from(_: ${f.ty}) -> Self { unimplemented!() }
          }
      }}
};
```

1. `$d:struct_or_enum` binds the declaration as parsed Rust. `d.all_fields` visits the direct fields of a struct or the fields of each enum variant. For this input it visits the I/O field and the text field.
2. `f.parent.fields` selects the fields of that particular variant. `let [_]` keeps the row only if the list has exactly one element. The underscore discards the value.
3. `f.attrs(#[from])` tries the complete attribute pattern on the field. There is one match for the I/O field and zero for the text field. Only the first row reaches the template.
4. `${f.ty}` copies the original type tokens. The three generic projections build a legal impl header for declarations with lifetimes, type parameters, defaults, const parameters or a where clause. For this enum they are empty.
5. The editor gets the return type from the generated function’s signature. `unimplemented!()` can fill the body when the rule only needs to describe that signature. See [Describe a result by its type](#describe-a-result-by-its-type) for function-like rules.

The registry rule also recognizes a source wrapped in `Option`. It matches `f.ty.last_segment` against the token pattern for `Option<Inner>` and binds `Inner` as the conversion source. A differently spelled type alias keeps its written type. [Type match and fallback](../expanders/th/thiserror-impl/1.0.69/error.rge)

## Choose what the expansion changes

One `.rge` rule file contains `macro_rules! Export { ... }`, with the exact export name from the manifest. Arms are tried in order. Each matcher must consume its entire input. The first matched arm supplies the result. A malformed result, an unsupported shape or an exhausted limit leaves the invocation without an expansion. An attribute whose expander produces no result keeps the written declaration.

| Arm | What it receives | What it can produce |
| --- | --- | --- |
| `(pattern) => { tokens };` | Arguments of a function-like macro | Rust in the position of the call |
| `(pattern) => opaque(Type);` | The same arguments | A value described by its type |
| `(pattern) => unknown reads { ... };` | The same arguments | References inside the call, with an unknown result type |
| `derive() (owner) => { items };` | The declaration and its visible attributes | Additional items, such as an impl |
| `attr(arguments) (owner) => { items };` | Arguments and the declaration after consuming this active attribute | A replacement declaration, several items, or an empty output that removes it |

Ordinary arms use Rust captures, fragment kinds and repetitions. A rule such as `(value = $v:expr) => { $v };` preserves its argument expression. An attribute arm that captures one `$owner:item` and returns exactly `$owner` keeps the written declaration and body. It can still describe reads in its arguments. The compiler for these arms uses the vendored Rust matcher.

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
`raw_sql` description to the query string. [Cargo caller](../upstream/se/sea-orm-macros/2.0.4/lib.rs)

An `unimplemented!()` stub can make the caller infer `!`. For example, the block
`{ let value: Statement = unimplemented!(); value }` never reaches its final expression.

The type can use captures, as in `($t:ty) => opaque(Vec<$t>);`. Use `opaque(_)` when the
surrounding Rust should infer the type. Without a type constraint, the result stays unknown.

`opaque(Type)` is the whole result of a function-like arm. Inside a template such as
`() => { opaque() };`, `opaque()` is an ordinary Rust call.

## Select parts of a declaration

Use `named_struct`, `tuple_struct`, `unit_struct`, `enum_item` or `struct_or_enum` when the rule needs parsed parts of its owner. Selections preserve written order. The caller's target cfg determines the visible fields, variants and conditional attributes. A derive may see a container helper after the derive that introduces it, and the helpers on its variants and fields. Several derives may read the same helper.

| Selection | Value |
| --- | --- |
| `d.name`, `d.vis`, `d.outer_attrs` | Name, visibility and remaining outer attributes. Copy outer attributes when a replacement should preserve other derives. |
| `d.impl_generics`, `d.type_generics`, `d.where_clause` | Parameters with defaults removed, arguments for the type, and the complete where clause |
| `d.variants`, `d.fields`, `d.all_fields` | Variants, direct fields, or all fields of the declaration |
| `v.name`, `v.fields`, `v.discriminant` | Variant name, fields and optional written `= expression` |
| `f.name`, `f.ty`, `f.parent` | Named field's name, complete field type, or its struct or variant |
| `f.attrs(from)` | One record for each attribute with this simple name, regardless of its arguments |
| `f.attrs(#[from($t:ty)])` | One record per complete pattern match. Each record contains the capture `t`. |
| `f.options(serde, (with = $p:literal))` | Matches among complete comma-separated options in each `#[serde(...)]` |
| `f.options(serde, bound, (serialize = $b:literal))` | Options inside nested `bound(...)` lists |

A structured substitution starts with `${` and ends with `}`. Use `${for f in s.fields sep(,) { ${f.name}: ${f.ty} }}` for a parameter list. Each row produces its body once. Separators appear only between nonempty results. A `let [one] = ...` clause requires exactly one match and names it. `let []` requires none. `when any { clauses }` or `when none { clauses }` tests a selection while keeping the outer row. This lets a derive change the default for all variants when a sibling opts in. [Sibling selection in From](../expanders/de/derive_more-impl/2.1.1/from.rge)

Use `let source = match f.ty.last_segment { (Option<$t:ty>) => { $t }; _ => { ${f.ty} }; }` to bind output tokens. The last arm is an explicit fallback. `${concat(set_, ${f.name})}` creates an identifier from its pieces. A name built this way belongs to the generated code. It does not give the editor an editable spelling for the whole name. [Generated input setters](../expanders/aj/ajika_macros/0.2.1/input.rge)

## Read an argument that disappears

The Rust returned by a macro can leave out a meaningful name from its input. An optional `reads { ... }` describes such names. For instance, a tracing option can refer to a parameter even though the macro leaves the function signature as written.

```rust
attr(skip($($p:ident),* $(,)?) $(, $($rest:tt)*)?) ($f:item) => { $f }
    reads { $(parameter($p);)* };
```

| Role | Editor meaning |
| --- | --- |
| `parameter($p)` | A binding in the annotated function's parameter list |
| `expr($e)` | A Rust expression. In a function-like call it uses the caller's lexical scope. |
| `ty($t)` | A Rust type in the caller's scope |
| `path_in_string($p, module)` | A path encoded in a string. The namespace can also be `type` or `value`. Each written segment can have its own target. |

For `#[serde(rename = "codec", with = "codec")]`, only the second string names a Rust module. A rule selects `with = $p:literal` and emits a single module-path read. Plain and raw strings with direct byte ranges are supported. Escaped strings requiring a decoded-to-source map are left alone. [Serde rule](../expanders/se/serde_derive/1.0.228/serialize.rge)

For an expression call, `($v:expr) => unknown reads { expr($v); };` exposes a bind argument without a promised result type. While typing `bind!(request.)`, the server can test one temporary member name to recognize the argument. It removes that name before asking for completions and keeps the call’s result unknown. This applies inside a selected expression and cannot publish declarations.

The editor can use an expander’s output for navigation without offering a rename. Rename additionally needs evidence that every affected occurrence has an editable source spelling. Rules cannot promise this for omitted inputs or manufactured names.

## Explain an option at the cursor

A bundle can define named Markdown descriptions in its manifest. A rule chooses which written
token receives a description. Here is an expander for an attribute that observes a function.

```toml
[descriptions]
level = "Selects the level used to record this operation."
```

```rust
macro_rules! observe {
    attr($($args:tt)*) ($f:fn_item) => { $f } reads {
        ${for opt in args.entries((level = $v:ident)) {
            note(${opt.head}, level, ::example::Level);
            expr(::example::Level::${opt.v});
        }}
    };
}
```

`entries((pattern), ...)` tries the patterns in order at each comma-separated entry. Each
match gives you its captures and `head`, the first written token of the entry. For example,
`opt.head` above points to the word `level` in the user's file. Rust fragments consume their
own internal commas. The selector can skip Rust meta options, type-valued options and empty dotted field names.
If the selector cannot establish the next boundary, its list is incomplete. A read or note
can still use a match found before that point. One match proves `when any` and disproves
`when none`. Proving absence or an exact count requires reaching the end. For example,
in `@custom, skip`, a rule looking for `skip` cannot assume it is absent.
If such a decision would change the generated Rust, the expander withholds its output.
Use `entry(name, (pattern))` to select the named capture from the first match. It returns
empty tokens only if the scan finishes without a match. You can use this to select a runtime crate override.

`note(token, description)` displays Markdown. An optional third argument is a Rust path for
Go to Definition. An unresolved path still leaves the description visible. This link gives
no permission to rename the option spelling. A captured enum variant can have both a real
Rust reference and a usage note. The token receiving a note must be a single token copied from the input.

A forwarding attribute that returns its captured `fn_item` can expose `expr($value)` in the
written function's parameter scope. Parameters, `self`, and generics are available. Locals
introduced inside the body are visible only inside that body. Other attributes and derives
can expose module-scope references, including enum variants. See the Ajika and tracing bundles
for complete rules.
