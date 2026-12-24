# Layout model and key notation

The layout model is the shared input contract consumed by every target
generator: one YAML file per language tag under `layouts/`. This document
pins the schema, the transforms tree, the key-escape grammar and the ISO key
order that desktop generators map layer tokens onto.

## Layout file schema

> [spec:kbdgen:def:layout.schema+1]
> A layout is one `layouts/<tag>.yaml` file: a YAML mapping, deserialised from
> an already-parsed YAML value, so string fields MUST be YAML strings (an
> unquoted number is an error). Unknown fields are ignored. Fields:
> `languageTag` (injected by the loader, overwriting any authored value);
> `displayNames` (required; BCP 47 tag → name, keys case-normalised);
> `decimal`; the optional target sections `windows`, `chromeOS`, `macOS`,
> `iOS`, `android`; `transforms`; `keyNames` (required `space` and `return`
> strings); and `longpress`, a mapping from key to one string that is split on
> whitespace into an ordered list of alternatives (used by Android and iOS).
> Absent optional fields are absent, not empty. The loader decodes no escapes
> in any field.

> [spec:kbdgen:req:layout.schema.targets+2]
> Each target section MUST follow its fixed structure. A platform is a mapping
> whose only field `layers` maps layer names to layer strings in YAML order;
> an unknown layer name is a deserialisation error.
>
> | Section | Platforms | Other fields | Layer names |
> |---|---|---|---|
> | `windows` | `primary` (required) | `config` {`locale`, `id`}, `deadKeys` | `default` `shift` `caps` `caps+shift` `alt` `alt+shift` `alt+caps` `ctrl` |
> | `chromeOS` | `primary` (required) | `config` {`locale`, `xkbLayout`}, `deadKeys` | `default` `shift` `caps` `caps+shift` `alt` `alt+shift` `ctrl` |
> | `macOS` | `primary` (required) | `deadKeys`, `space` (parsed, unused) | Windows set plus `cmd` `cmd+shift` `cmd+alt` `cmd+alt+shift` |
> | `iOS` | `primary`, `iPad-9in`, `iPad-12in` (all optional) | `config` {`proofingPackage`, `proofingTag`}, `deadKeys` | `default` `shift` `caps` `alt` `alt+shift` `symbols-1` `symbols-2` |
> | `android` | `primary`, `tablet-600` (both required) | `config` {`proofingPackage`, `proofingTag`} | `default` `shift` |
>
> Config fields are optional. `deadKeys` maps a layer name to the list of key
> outputs that are dead keys on that layer.

## Proofing package

> [spec:kbdgen:def:layout.proofing+2]
> `proofingPackage` and `proofingTag`, two YAML strings in `iOS.config` and
> `android.config`, and in a v4 layout in `targets.iOS` and
> `targets.android` (`ldml.yaml.targets`), name the proofing bundle the
> keyboard spells with. `proofingPackage` is the Pahkat package that holds
> it: `main/proofing-<language>`, where `<language>` is the name of the
> language's `lang-*` repository after `lang-` (`sme`, `est-x-utee`).
> `proofingTag` is the bundle's name in that package, the language tag of
> its speller (`se`, `et-x-utee`). The bundle's path in the installed package
> is `share/divvun/proofing/<proofingTag>.drb`. kbdgen uses both names as
> written and derives neither from the other, since a repository has a
> three-letter code where a language tag may have two.
>
> `<language>` MUST be a well-formed language tag in its normalised form
> whose first subtag has three letters; any other `proofingPackage`,
> `main/proofing-se` among them, fails loading with an error naming the
> file, the field and the form to write. kbdgen does not check that the
> package exists or holds the bundle.

> [spec:kbdgen:req:layout.proofing.tag+1]
> A package holds one bundle per speller of its language: `main/proofing-crk`
> holds `crk.drb`, `crk-Cans.drb` and `crk-x-macron.drb`. So `proofingPackage`
> and `proofingTag` MUST come together: with only one of them, loading fails
> with an error naming the file and the missing key. Loading MUST also fail,
> naming the file and the key, when `proofingTag` is not a well-formed
> language tag, so that the path cannot leave the folder, or when its subtags
> before `-x-` are not in their normalised form (`crk-cans`). The private-use
> subtags are used as written (`fkv-x-Jok`), since the bundles' names keep
> their case.

> [spec:kbdgen:req:layout.proofing.speller-keys+3]
> `spellerPackageKey` and `spellerPath`, which named a speller where
> `proofingPackage` and `proofingTag` go, are deprecated. Older versions of
> kbdgen read only those two, so a layout may have both pairs and serve
> either version. kbdgen MUST accept each of the deprecated keys with any
> value, null included, whether or not the layout has the new pair. It MUST
> NOT use them, nor derive the new names from them, since a package and its
> speller are not always named alike.
>
> kbdgen MUST warn once per layout file that has them, not once per key.
> When every section with a deprecated key also has a `proofingPackage`, the
> warning says that the deprecated keys are ignored and can be deleted once
> no older kbdgen reads the layout. Otherwise it names the sections without
> one and says that the keyboard gets no speller there, and how to write
> `proofingPackage` and `proofingTag`.
>
> - For a v3 layout, `kbdgen target ios` and `kbdgen target android` log the
>   warning, each about the section it builds. No other command does, since
>   the keys concern only phones.
> - A v4 layout warns when it is loaded (`ldml.yaml.strict`), as no phone
>   target builds one yet (`ldml.yaml.coexistence`).
> - `kbdgen ldml migrate` writes neither key and reports the warning as M10
>   (`ldml.migrate.fields`).

## Transforms

> [spec:kbdgen:def:layout.transforms+1]
> `transforms` is an ordered tree for dead-key composition: a mapping from a
> dead key's output to a node, where a node is a leaf (YAML string: composed
> output) or a branch (mapping from the next input to a child node). Every
> key MUST be a YAML string and every value a string or a mapping, so digits
> MUST be quoted; anything else fails loading with a deserialisation error
> naming the layout file.

> [spec:kbdgen:req:layout.transforms.dead-key-entries+1]
> Generators treat each top-level entry as one dead key. The macOS, iOS and
> Android generators support exactly one level of branching: a branch child
> that is itself a branch panics (`todo!`), and a top-level leaf is ignored
> with a warning naming the layout and the dead key. The child keyed by a
> single space, the transform escape, is the dead key's standalone
> (terminator) output. Windows requires it for every dead key that occurs in
> its layers, and macOS for every top-level branch once any layer has
> `deadKeys`; there it MUST be a leaf, and a missing or non-leaf escape is an
> error naming the dead key. iOS and Android do not require it.

## Key notation

> [spec:kbdgen:syn:keys.escape+2]
> A key escape is `\u{H}` with H 1–6 hex digits of either case (regex
> `\\u\{([0-9A-Fa-f]{1,6})\}`). Decoding replaces every match anywhere in a
> string with the character of scalar value H; non-matching text (`\u{}`,
> seven digits, `\u` without braces) stays verbatim. H outside the Unicode scalar values
> (surrogates, above U+10FFFF) panics, except in the Windows layout input
> where it is fatal (`kbdl.input.bundle`); the U+FEFF fallback for unparseable
> hex is unreachable. Whitespace outputs MUST be escaped (e.g. `\u{20}`) because
> layers are split on whitespace. Windows decodes each layer token (not
> `deadKeys` or transforms), and macOS decodes every `output` attribute it
> writes, transform outputs included, while matching against raw tokens.
> ChromeOS migrates the layout (`ldml.chromeos.input`), which decodes every
> string as v4 does (`ldml.yaml.escape`, defect M14). iOS and Android emit
> all strings undecoded.

> [spec:kbdgen:def:keys.iso-order+1]
> The ISO key order is the fixed sequence of 49 ISO/IEC 9995 positions,
> indices 0–48: `E00`–`E12` (13 keys, starting left of `1`), `D01`–`D12`,
> `C01`–`C12`, `B00`–`B11` (`B00` is the extra ISO key left of `B01`; `B11` is
> Brazilian-only). The v3 desktop key tables (Windows scancode/VK, macOS
> key code) each cover exactly the first 48 positions, `E00`…`B10`, in this
> order; nothing maps `B11`.

> [spec:kbdgen:req:keys.iso-order.desktop-layers+2]
> For Windows and macOS, every `primary` layer string is split on
> whitespace (newlines included) and token *i* is assigned to position *i*
> of the 48-key order `E00`…`B10`. Each layer MUST have at least 48 tokens;
> fewer is an error naming the layout, the layer, the token count and the 48
> required. Tokens past the 48th are silently ignored, so a 49th `B11` token
> has no effect. A ChromeOS layout is migrated instead
> (`ldml.chromeos.input`), where a layer with other than 48 tokens blocks
> (`ldml.migrate.defects`, M05) and the build fails naming the layout.
