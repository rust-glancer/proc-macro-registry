# Expander language reference

Use the [guide](language.md) to write a first rule and [the test instructions](expanders.md#write-test-cases)
to check what it gives the editor.

- [Arms and results](#arms-and-results)
- [Captures and repetitions](#captures-and-repetitions)
- [Templates and selections](#templates-and-selections)
- [Choices](#choices)
- [Attributes and argument lists](#attributes-and-argument-lists)
- [Incomplete input](#incomplete-input)
- [Rust declarations](#rust-declarations)
- [Generated identifiers](#generated-identifiers)
- [Reads and notes](#reads-and-notes)
- [Errors and limits](#errors-and-limits)

## Arms and results

A file for one export contains a `macro_rules! Export { … }` definition. The manifest supplies
the export name, macro kind and Rust edition. The compiler checks every arm and
branch. At a call, arms are tried in file order. Each pattern must match its entire
input. The first match ends the search, even if its result is empty or invalid.

| Arm | Allowed results |
| --- | --- |
| `(pattern) => …;` | `{ Rust }`, `opaque(Type)` or `unknown` |
| `derive() (owner) => …;` | `{ items }` alongside the original declaration |
| `attr(arguments) (owner) => …;` | `keep`, `keep { siblings }`, `{ replacement }`, `remove` or a choice between these results |

A function-like macro can generate Rust in the position of the call. Use `opaque`
in expression or statement position to provide only a type. `opaque(_)` leaves
inference to the surrounding code. `unknown` recognizes the call without supplying
a type. All results allow `reads { … }` before the arm's final semicolon.

An attribute sees the item after consuming that attribute. `keep` continues with the
remaining attributes, even when the rule also emits siblings. A successful replacement
or `remove` ends processing of the written item. Earlier siblings survive. A literal
empty replacement is an error. A replacement that computes no tokens, or generates
unusable Rust for that position, leaves the written item available to later attributes.
See [attribute examples](language.md#decide-what-happens-to-an-annotated-item).

### Sharing a rule between exports

Several `[[macros]]` entries can point to one file. List each export in
that file, including exports with feature, version or target requirements.
Each keeps its own requirements, tests and override settings.

```rust
macro_rules! {
    exports $Trait($op) {
        AddAssign(add_assign),
        SubAssign(sub_assign),
    }

    derive() ($s:struct_or_enum) => {
        ${when none s.attrs($op) {
            impl ${s.impl_generics} ::core::ops::$Trait for ${s.ty} ${s.where_clause} {
                fn $op(&mut self, rhs: Self) { unimplemented!() }
            }
        }}
    };
}
```

For `SubAssign`, the compiler reads `$Trait` as `SubAssign` and `$op` as
`sub_assign` in both the selector and the method. Each column supplies one
identifier. These names are reserved for the table throughout the rule.
A table with no substitutions can simply say `exports { get, post, put }`.

A missing, duplicate or unreferenced row fails `registry check`. A valid
identifier can still be the wrong method name, so test every export.
Keep separate files when the logic differs.

## Captures and repetitions

Use Rust macro syntax for delimiters, literal tokens and captures. The fragment
kinds are `block`, `expr`, `expr_2021`, `ident`, `item`, `lifetime`, `literal`,
`meta`, `pat`, `pat_param`, `path`, `stmt`, `tt`, `ty` and `vis`. The edition
affects `expr` and `pat`. An owner can also be a single [parsed declaration](#rust-declarations).

**Use `$args:tokens` for the rest of a group.** It captures a single sequence,
including its separators, and can be empty. Nothing can follow it in that group.
In `($path:literal $(, $args:tokens)?)` the optional tail reaches the end of the
input. In `$(f($args:tokens)),*` each call supplies its own closing parenthesis.
Inside `entries`, use a delimited pattern such as `(skip($names:tokens))`.
A bare tail would consume the boundary between entries and is rejected.

**Use `$(…)` when individual values matter.** For example, the argument names
and types below belong to the same method, even when a method has no arguments.

```rust
macro_rules! methods {
    ($( $method:ident ( $( $arg:ident : $ty:ty ),* ) );*) => {
        $(fn $method($($arg: $ty),*) {})*
    };
}
```

For `get(a: A, b: B); reset(); set(c: C)` the outer repeat runs three times.
The inner repeat runs twice, zero times, then once.

- Match the operators `*`, `+` or `?` at each level in the same order as the
  pattern. You can change the separator. An optional group cannot have one.
- Every template repeat must use a capture from its matcher group. Captures
  from one group advance together. Independent groups cannot be paired just
  because their lengths agree. An outer value can be reused inside a repeat.
- The same rules apply inside a local pattern or selector. If `opt` captured
  `$($x:ident),*`, use `$( ${opt.x} ),*` inside the row that bound `opt`.
  A `for` loop over a selection never consumes a matcher repetition.

| Operation | Meaning in the example |
| --- | --- |
| `${index()}` | Zero-based index in the innermost repeat |
| `${index(1)}` | Inside the argument repeat, the index of the method |
| `${count($arg)}` | Outside both repeats, the number of methods. Inside a method, the number of its arguments. |
| `${count($arg, 1)}` | Outside both repeats, the total number of arguments |
| `${ignore($arg)}` | Use the capture to drive a repeat without printing it |

## Templates and selections

Write Rust tokens literally. `$x` or `${x}` copies a value, `${x.ty}` copies a
property, `$crate` refers to the defining crate and `$$` emits a dollar sign.
Use plain paths such as `x.ty` in clauses. A pattern introduces fresh captures.
Reusing a name shadows an outer binding. It does not test equality with that binding.

A block such as `${for f in s.fields sep(,) { ${f.ty} }}` starts with the names
visible at that point. Each field creates a row, meaning a set of bindings for
one evaluation of the body. Clauses run in written order without separators.
A failed filter drops just that row. `sep(…)` goes before the body and inserts
literal tokens between nonempty results.

| Clause | Effect on one row |
| --- | --- |
| `for f in s.fields` | Continue once per field in order. Use `for _` to ignore the value. |
| `let t = f.ty` | Retain the value, including its properties and source locations. |
| `let text = { … }` | Render the inner template once as tokens. The outer braces are omitted. |
| `let (Option<$t:ty>) = f.ty.last_segment` | Match the whole value and bind `t` on success. |
| `let () = f.receiver` | Require a known empty token sequence. |
| `let [a, _, c] = xs` | Require exactly three elements and bind the first and third. `[]` means none, `[_]` exactly one. |
| `when any f.attrs(key)` | Continue if at least one attribute matches. |
| `when none { for f in s.fields when any f.attrs(key) }` | Continue if no field has the attribute. Bindings inside the guard stay local. |

`let xs = select { … yield path }` retains one value per surviving row. Use at
least one clause before `yield`. You can yield a Rust node, a record or tokens,
including empty tokens. To yield the elements of another list, visit them with
`for` first. Order, duplicates and source locations survive. A selection or record
cannot be printed directly. Visit the selection or select a field of the record.

Use `let [key] = select { for f in s.fields when any f.attrs(key) yield f }` to
require one marked field. Two markers on that field still produce one row.
Changing the guard to `for _ in f.attrs(key)` would produce two rows and fail
the count. See [reusing a selection](language.md#select-parts-of-a-declaration).

## Choices

Use `match path` to try complete token patterns or `match` with guards to ask
several questions. Each branch ends in a semicolon. A final `_` branch is required.
The first successful branch wins, even if it emits nothing. Its captures are local.

```rust
macro_rules! Flags {
    derive() ($s:named_struct) => {
        impl ${s.impl_generics} ${s.ty} ${s.where_clause} {
            ${for f in s.fields
              let name = match f.name {
                  (enabled) => { is_enabled };
                  _ => { ${concat(has_, ${f.name})} };
              }
              match {
                  when any f.attrs(hidden) => {};
                  _ => { fn $name(&self) -> bool { unimplemented!() } };
              }}
        }
    };
}
```

For `struct Item { enabled: bool, id: u64, #[hidden] name: String }` the methods
are `is_enabled` and `has_id`. The first choice binds the tokens of a method name.
The second emits a method or nothing for each field. Both forms also work in `reads`. A choice directly after
an attribute's `=>` selects a whole attribute result once. A loop inside its
template cannot change the decision to keep, replace or remove the item.

## Attributes and argument lists

| Selector | What it returns |
| --- | --- |
| `f.attrs(key)` | One record per active attribute with the simple name `key`, regardless of arguments |
| `f.attrs(#[key($args:tokens)])` | One record with `args` for each complete attribute match |
| `f.options(serde, (with = $p:literal))` | One record with `p` for each matching option in `#[serde(…)]` |
| `f.options(index, (ignore), (skip))` | One record per matching option, in input order |
| `f.options(builder, setter, (skip))` | Matches inside each `setter(…)` list. Additional names can descend further. |
| `args.entries((a = $v:expr), (b))` | Records for matching entries, each with `head` and the captures of the chosen pattern |
| `args.entry(v, (a = $v:expr))` | The first matching `v`. Every alternative must provide the requested single value. |

`attrs` and `options` inspect active attributes, including those introduced by
`cfg_attr`. Use `options` for Rust meta lists. For custom arguments, capture
the list with `attrs` and use `entries` on that capture.

`options` tries the parenthesized patterns from left to right for each
entry. The first match wins. A guard can accept several forms such as
`when any f.options(builder, (default), (default = $value:expr))`.
With several patterns, a loop can read a capture only if every pattern
binds it outside a repetition. Here only one pattern binds `value`, so use
a separate selector to read it. Use a single pattern for repeated captures.

`entries` tries its patterns in order at the start of each entry. A match
must consume an entry and reach the next comma or the end. Rust fragments can
contain internal commas, as in `ty = Result<A, B>`. A trailing comma is allowed.
To get past an unrelated entry the scanner tries `ident = type`, a Rust meta item,
then a dotted identifier such as `request.id`. If it cannot find a boundary it stops there.

Only `entry` and `entries` reserve `head`. This is the first written token of the
entry. In the table above the `a` pattern binds `v` and the `b` pattern does not.
Use `match opt.head` to distinguish them. Two alternatives may share a head or
start with a variable. Use separate selectors if the head cannot tell you which
shape you have. Reading a missing field fails the expansion.

## Incomplete input

A partially written list can have known matches. A test for absence needs more
evidence than a test for presence.

| Input scanned by `args.entries((skip))` | `when any` | `when none` | `let [_]` |
| --- | --- | --- | --- |
| `other` | No | Yes | No |
| `skip` | Yes | No | Yes |
| `skip, @` | Yes | No | Undecided |
| `skip, skip, @` | Yes | No | No |
| `@custom, skip` | Undecided | Undecided | Undecided |

`entry` can return a known first match immediately. If the scan finishes without
a match, it returns empty tokens. A miss during an incomplete scan is unknown.

An undecided branch blocks later alternatives, including the fallback. When
generated Rust depends on an unknown value or an incomplete loop, the editor
withholds that output. This avoids publishing a function with half its parameters.
An attribute keeps the written item. Complete independent reads and notes can
survive. An undecided part of `expr(…)` withholds that whole statement.

## Rust declarations

Use one of these captures as the complete owner pattern of an attribute or
derive. An ordinary `$item:item` capture gives you tokens. These patterns also
let you inspect specific parts of the declaration.

| Pattern | Matches |
| --- | --- |
| `$s:named_struct`, `$s:tuple_struct`, `$s:unit_struct` | A struct with the corresponding field form |
| `$d:struct_or_enum`, `$e:enum_item` | Either kind, or just an enum |
| `$f:fn_item` | A function or method |
| `$t:trait_item`, `$i:impl_item` | A trait or an impl |

Use `name` on named declarations, `vis` on declarations with visibility and
`outer_attrs` for the remaining outer attributes. A missing optional part, such
as an omitted return type, gives empty tokens. A property that does not apply
to the declaration is an error. When several kinds are possible, check the kind
or match the written syntax before using a property specific to one kind.

Selections visit active declarations in source order. Copying a whole group,
such as a function's parameter list, keeps the written syntax including attributes.

### Structs, enums and types

| Property | Value |
| --- | --- |
| `d.fields` | Direct fields of a struct or variant. Empty for an enum. |
| `d.variants` | Variants of an enum |
| `d.all_fields` | Fields of a struct or the fields of each variant in turn |
| `v.name`, `v.fields`, `v.discriminant` | Variant name, its fields and the optional `= expression` |
| `f.name`, `f.ty`, `f.parent` | Name on a named field, field type, and the containing struct or variant |
| `f.ty.last_segment` | For `std::option::Option<T>`, the tokens `Option<T>`. Empty on a non-path type. |

These operations inspect the written syntax. Matching `Option<$t:ty>` cannot
recognize a type alias unless the alias itself matches the pattern.

### Generics and predicates

For `struct Row<'a, T: Clone = String, const N: usize = 2> where T: Send { … }`
the following properties serve different parts of a generated declaration.

| Property | Result |
| --- | --- |
| `d.generics.tokens` | `<'a, T: Clone = String, const N: usize = 2>` |
| `d.impl_generics` | `<'a, T: Clone, const N: usize>` |
| `d.type_generics` | `<'a, T, N>` |
| `d.where_clause` | `where T: Send` |
| `d.generics.params` | Three parameters in order |
| `d.generics.predicates` | One predicate, `T: Send` |

The same properties apply to functions, traits, impls and associated types.
On a struct or enum, `${d.ty}` also gives the name with its own arguments,
here `Row<'a, T, N>`. On a field, `${f.ty}` is still the field's written type.

Absent lists are empty. Whole copies include the written delimiters or `where`
keyword. Individual parameters and predicates omit the separating comma.
A comma inside `T: Trait<A, B>` stays inside that predicate.

To add parameters, arguments or predicates, pass one template in parentheses.
The projection supplies the delimiters and the comma between the two lists.

| Template | Result for `Row` |
| --- | --- |
| `${d.impl_generics('view, I)}` | `<'view, 'a, T: Clone, const N: usize, I>` |
| `${d.type_generics(State)}` | `<'a, T, N, State>` |
| `${d.where_clause(T: Copy)}` | `where T: Copy, T: Send` |

Put any new lifetimes first. They precede the original parameters or arguments.
Extra types and consts come last. The rule chooses names and handles conflicts.
Extra predicates come before the caller's predicates. A trailing comma is fine.
An empty addition keeps the original header, including the absence of a list.
An unfinished input that prevents computing an addition withholds the generated
items. A rule can compute additions with a loop or a local binding.

Each parameter has a `name`, including the apostrophe of a lifetime, and a
`kind` of `lifetime`, `type` or `const`. Lifetime and type parameters expose
`bounds` without the colon. A const parameter exposes `ty`. Use `default` for
the optional type or const default without `=`.

### Functions and methods

For `pub async fn run<T>(value: T) -> T where T: Copy { value }`, use
`f.signature` to copy everything from `pub` up to the body. It excludes outer
attributes, the body and any terminating semicolon. To change just part of the
header, combine the following properties with the generic properties above.

| Property | Result in this example |
| --- | --- |
| `f.vis`, `f.qualifiers`, `f.name` | `pub`, `async`, `run` |
| `f.params_tokens` | `(value: T)` including parentheses |
| `f.params` | One parameter with `kind` of `typed`, `pattern` of `value` and `ty` of `T` |
| `f.receiver` | Empty. On a method this could be `&mut self`. |
| `f.return_clause`, `f.return_ty` | `-> T` and `T` |
| `f.body` | `{ value }` including braces. Empty for a declaration without a body. |

Qualifiers include tokens such as `unsafe` and `extern "C"` before `fn`.
The `params` selection includes the receiver when present. Parameter kinds
are `receiver`, `typed`, `unnamed` and `variadic`. A pattern may destructure a
value. Copy `$p` to keep the whole parameter as written, including a receiver
such as `&self`. The [Actix rule](../expanders/ac/actix-macros/0.2.5/main.rge)
checks the qualifiers and receiver before rewriting a function.

### Traits and impls

Both expose `qualifiers` and `members`. A trait has `supertraits` without the
colon. An impl has `self_ty` and `trait_path`, which is empty for an inherent impl.

| `m.kind` | Properties of a member |
| --- | --- |
| `method` | The function properties above, including `receiver` and any default body |
| `type` | `name`, generics, `bounds` and the optional right side in `value` |
| `const` | `name`, `ty` and the optional expression in `value` |
| `macro`, `other` | Copy the member as `$m` or decline to generate the wrapper |

For example, `for m in t.members let (method) = m.kind` visits only methods.
If a wrapper requires *every* method to take `&self`, check that condition
before emitting the wrapper. Filtering inside the loop would silently omit
methods the wrapper needs to implement.

## Generated identifiers

`${concat(set_, ${f.name})}` builds one identifier with no separator between
pieces. Supply at least two pieces. Each must produce one identifier, `_`,
a string literal without escape decoding, or an unsuffixed decimal integer.
An identifier contributes its spelling without `r#`. A string contributes its
contents. Empty strings are allowed. The result must be a valid identifier in
the bundle's edition. Keywords use a raw spelling where Rust permits one.

The case operations take a path to one identifier and follow the word boundaries
of `heck` 0.5.

| Input | Operation | Result |
| --- | --- | --- |
| `XMLHttpRequest` | `${snake_case(v.name)}` | `xml_http_request` |
| `user_id` | `${upper_camel_case(f.name)}` | `UserId` |
| `HasItem` | `${concat(is_, ${snake_case(v.name)})}` | `is_has_item` |
| `r#type` | `${concat(set_, ${f.name})}` | `set_type` |

Copied tokens retain their locations. A name with a fixed prefix or suffix,
such as `OrderBuilder`, can still point back to `Order`. A case conversion or
a combination of several computed pieces has no such simple rename. A generated
name cannot serve as a copied input token for a note.

## Reads and notes

Write `reads { … }` after the result and before the final semicolon. It sees
the original arm captures. It can use its own clauses, choices and repetitions.
Every emitted statement ends with `;`. Reads and notes each keep their own
order and duplicates.

| Statement | Editor meaning |
| --- | --- |
| `parameter($p);` | A written parameter name on the annotated function |
| `expr($e);` | An expression in the surrounding scope, including caller locals in a function body |
| `ty($t);` | A type in the surrounding Rust scope |
| `path_in_string($s, module);` | A path in a string. The namespace can be `module`, `type` or `value`. |
| `where_in_string($s);` | Predicates in a string without the `where` keyword |
| `note($token, help);` | Hover text from `help` in the manifest's `[descriptions]` table |
| `note($token, help, ::api::Mode);` | The same text with a Rust path for Go to Definition |

A note targets one copied input token, such as an identifier or literal. A group
cannot be its target. String reads need a direct mapping back to the written
characters. Prefer plain or raw strings. See the [Serde rule](../expanders/se/serde_derive/1.0.193/serialize.rge)
for field paths and bounds, and the [guide](language.md#explain-an-option-at-the-cursor)
for an example combining a note with an expression read.

## Errors and limits

[Check the bundle](expanders.md#run-the-tests) after editing a rule. The compiler
can catch a misspelled fragment, an invalid property or a repetition at the wrong
depth even if no case reaches that branch. Check the reported arm, line and
column in the rule file. A property on a mixed list or a statement assembled from
captures can also fail when a particular invocation supplies the values.

A rule file can contain up to 128 arms and 128 KiB of source. The checker
limits the definition to 16,384 tokens and a nesting depth of 48. Expansion also limits the
size of inputs and outputs. Attempted arms, nested matches, selections and
rendering share a work limit for the call. If a rule reaches that limit, look
for a repeated scan of the same list. Bind the selection once and reuse it.
