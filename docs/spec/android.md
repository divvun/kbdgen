# Android

The Android target patches a clone of the `giellakbd-android` app with one
keyboard for each bundle layout that has an `android` section. Paths are
relative to `{out}/repo/app/src/main` unless noted. `{out}` is the
canonicalised `-o` directory.

Generation edits the checkout in place, and runs again on a checkout it
has already generated into whenever `{out}/repo` is reused. Running it any
number of times with one bundle leaves the files that running it once
does. Files kbdgen creates are rewritten whole. In the template's own
files, each edit replaces what an earlier run put there instead of adding
to it, and the subtypes, strings and files of a layout that has left the
bundle are removed (`[spec:kbdgen:req:android.metadata]`,
`[spec:kbdgen:req:android.metadata.strings]`).

## Toolchain

> [spec:kbdgen:req:android.dependencies+3]
> The `target android build` steps are listed in
> `[spec:kbdgen:sem:pipeline.steps]`. The clone step MUST run
> `git clone --branch proofing-bundles
> https://github.com/divvun/giellakbd-android repo` with `{out}` as the
> working directory: that branch holds the app that spells with proofing
> packages, while the `main` that older versions of kbdgen clone holds the one
> that reads `.bhfst` spellers. If `git` cannot be started, the step fails. A
> non-zero exit is not an error when `{out}/repo` is a directory, for
> example a checkout left by an earlier run, and later steps reuse whatever
> checkout is there. Otherwise a non-zero exit is an error naming the
> command and including its stderr.
>
> kbdgen downloads no libraries. The app declares every dependency, native
> libraries included, in its own Gradle build, along with its minimum SDK
> and ABIs, and kbdgen writes nothing that sets them.

## Layout XML

> [spec:kbdgen:def:android.layout-xml]
> The Android layout XML is the resource set written per layout, named by
> the sanitised keyboard name `{name}`:
> - `rows_{name}.xml` and `rowkeys_{name}{n}.xml`, in both `res/xml` (from
>   `primary`) and `res/xml-sw600dp` (from `tablet-600`);
> - `res/xml/kbd_{name}.xml`, which contains one
>   `<include latin:keyboardLayout="@xml/rows_{name}"/>`;
> - `res/xml/keyboard_layout_set_{name}.xml`.
>
> The layout set contains these `<Element>` entries, in order:
> - `alphabet` (with `latin:enableProximityCharsCorrection="true"`),
>   `alphabetAutomaticShifted`, `alphabetManualShifted`,
>   `alphabetShiftLocked` and `alphabetShiftLockShifted`, all pointing to
>   `@xml/kbd_{name}`;
> - `symbols`, `symbolsShifted`, `phone`, `phoneSymbols` and `number`,
>   pointing to `@xml/kbd_symbols`, `kbd_symbols_shift`, `kbd_phone`,
>   `kbd_phone_symbols` and `kbd_number`.
>
> Tokens are whitespace-split from each layer line and emitted undecoded.

> [spec:kbdgen:def:android.layout-xml.name+1]
> The sanitised keyboard name is derived from `displayNames.en`; generation
> fails with `{tag}: displayNames has no 'en' entry` if that entry is
> missing. The steps are:
> 1. Lowercase it.
> 2. Replace each space and `-` with `_`.
> 3. Delete `(` and `)`.
> 4. Replace every character outside `[a-z0-9]` with `x`.
>
> Step 4 also replaces the underscores added in step 2. For example,
> `Northern Sami (Norway)` becomes `northernxsamixnorway`. Layouts whose
> names collide overwrite each other's files.

> [spec:kbdgen:req:android.layout-xml.rows+1]
> An `android` section MUST have both `primary` and `tablet-600` platforms,
> and each platform MUST have a `default` layer. For each platform, line `i`
> of the `default` layer goes into the `<default>` element of
> `rowkeys_{name}{i+1}.xml`, and line `i` of the `shift` layer goes into its
> `<case latin:keyboardLayoutSetElement="alphabetManualShifted|alphabetShiftLocked|alphabetShiftLockShifted">`
> element. The key width `w` is `100/L` on phone and `90/L` on tablet, where
> `L` is the longest token count of any `default` line, formatted as the
> shortest round-trip `f64` (for example `10` or `9.090909090909092`). The
> rows file inserts one
> `<Row><include latin:keyboardLayout="@xml/rowkeys_{name}{i+1}" latin:keyWidth="{w}%p"/></Row>`
> per line, in line order, between the template's `key_styles_common` and
> `row_qwerty4` includes. With `k` rowkeys files written, kbdgen then deletes
> `rowkeys_{name}{n}.xml` for `n` from `k+1` up to the first `n` with no
> such file, so rows left by an earlier run with more lines go.

## Keys

> [spec:kbdgen:req:android.keys+1]
> Each token MUST become a `<Key>` element.
>
> On lines 1 and later:
> - `\s{shift}` gets `latin:keyStyle="shiftKeyStyle"` and
>   `latin:keyWidth="{f:.2}%"`, where `f = (100 − w·(N−S))/S`. `N` is the
>   number of tokens on the line and `S` the number of tokens starting with
>   `\s`. The base is 100 even on tablet.
> - `\s{backspace}` gets `deleteKeyStyle` and `keyWidth="fillRight"`.
> - Every other token, including other `\s{…}` tokens, gets
>   `latin:keySpec` set to the raw token. A lone `\` becomes `\\`.
>   - `latin:keyLabelFlags="preserveCase"` is added only when the language
>     tag is exactly `lut`.
>   - A `longpress` entry for the exact token adds `latin:keyHintLabel`, set
>     to its first value, and `latin:moreKeys`, set to the values joined
>     with `,`. An empty list is an error naming the layout, the platform,
>     the layer, the 1-based line and the token.
>
> On every line, a token equal to a top-level `transforms` key also gets
> `latin:deadKey="True"`.

> [spec:kbdgen:req:android.keys.number-row]
> On line 0 of every layer and platform:
> - `\s{shift}` and `\s{backspace}` get only their `keyStyle`.
> - Every other token at 0-based position `k` (special tokens included in
>   the count) gets `keySpec` and, where it applies, `preserveCase`.
>   - For `k ≤ 9`, it also gets `latin:keyHintLabel` and
>     `latin:additionalMoreKeys`, both set to the digit `(k+1) mod 10`.
>   - A longpress entry adds `latin:moreKeys` only; it never sets the hint
>     label.
>
> No line-0 key has a `keyWidth`.

## Transforms

> [spec:kbdgen:req:android.transforms+4]
> Transforms are interpreted per `[spec:kbdgen:req:layout.transforms.dead-key-entries]`.
> Flattening runs for every layout in the bundle before the `android` check,
> so a nested transform in a layout that has no `android` section still
> panics `target android generate`. A top-level leaf still counts as a dead
> key and gets an empty inner map. For each Android layout, kbdgen MUST
> write `assets/layouts/{languageTag}.json` as pretty JSON:
> `{"transforms": {deadKey: {next: output}}, "proofing": {"package": proofingPackage, "path": bundlePath, "channel": proofingChannel}}`,
> with the package of `android.config`, the path of the bundle it picks
> (`[spec:kbdgen:def:layout.proofing]`) and the target's channel
> (`[spec:kbdgen:req:bundle.structure.targets.proofing-channel]`). `proofing` is `null` when the layout
> has no `proofingPackage`; the transforms are written either way.

## Metadata

> [spec:kbdgen:req:android.metadata+3]
> `res/xml/method.xml` and `res/xml/spellchecker.xml` MUST already exist;
> otherwise generation fails with `open {path}`. `{sub}` is the language
> tag with `-`→`_`, lowercased. kbdgen writes these subtypes:
> - `method.xml`:
>   `<subtype android:icon="@drawable/ic_ime_switcher_dark" android:imeSubtypeMode="keyboard" android:label="@string/subtype_{sub}" android:imeSubtypeLocale="{tag, -→_}" android:imeSubtypeExtraValue="KeyboardLayoutSet={name},AsciiCapable,EmojiCapable" android:isAsciiCapable="true"/>`
> - `spellchecker.xml`:
>   `<subtype android:label="@string/subtype_{sub}" android:subtypeLocale="{locale}"/>`
>
> `{locale}` is a tag in lowercase as it is (`se`, `crk-x-macron`), and any
> other, which has a script or a region, with its second subtag in uppercase
> and `-`→`_` (`smj_NO`, `crk_CANS`). A text field splits the
> `subtypeLocale` of the subtype it is to use at `_` into the language,
> country and variant of a `java.util.Locale`, and gets a spell checker for
> the subtype whose `subtypeLocale` is that `Locale`'s `toString()`: the
> language in lowercase and the country in uppercase. Without one it gets the
> last subtype with that language before the `_`, another layout's speller,
> or none. Of the forms that pass this, `{locale}` is the one that the app,
> which is given the string, reads as the tag again, and that leaves the
> lowercase tags alone: Android keeps the user's choice of spell checker as a
> hash of the string. kbdgen writes no `android:languageTag`: the text field
> would make its `Locale` from that, whose `toString()` (`crk__#Cans`) the
> app could not read.
>
> A `<subtype>` child of the root is kbdgen's when its attributes, in any
> order, are exactly the ones above for the tag it carries in
> `imeSubtypeLocale` or `subtypeLocale` (with `_`→`-`, and its case
> normalised) and, in `method.xml`, the `{name}` in its
> `imeSubtypeExtraValue`. The template's subtypes are not: the `method.xml`
> one has a `subtypeId`, and the `spellchecker.xml` one is labelled
> `subtype_generic`.
>
> Each file is processed the same way:
> 1. Every kbdgen subtype is removed. Its tag, and in `method.xml` its
>    `{name}`, are what an earlier run generated.
> 2. If none was removed and some layout has an `android` section, the
>    file's first remaining `<subtype>`, the template's placeholder, is
>    removed too, if there is one. An earlier run that generated a subtype
>    has already removed the placeholder.
> 3. In bundle layout order, each Android layout appends its subtype.
>
> A run on a checkout kbdgen has generated into therefore leaves the same
> subtypes as a run on a fresh clone, and duplicates that earlier kbdgen
> versions appended are dropped. If no layout has an `android` section,
> kbdgen only logs a warning, keeps the placeholder, and every step still
> runs. A run with no Android layout after one with them leaves no
> placeholder; the next run with layouts then removes the template's next
> subtype, if it has one.
>
> For a tag an earlier run generated that has no Android layout in the
> bundle, kbdgen deletes `assets/layouts/{tag}.json` and logs
> `Removing {tag}: an earlier run generated it, and the bundle has no Android layout for it`.
> For a `{name}` an earlier run generated that no Android layout has, it
> deletes that keyboard's layout XML (`[spec:kbdgen:def:android.layout-xml]`):
> `res/xml/kbd_{name}.xml`, `res/xml/keyboard_layout_set_{name}.xml`, and in
> both `res/xml` and `res/xml-sw600dp` `rows_{name}.xml` and
> `rowkeys_{name}{n}.xml` for `n` from 1 up to the first `n` with no such
> file. Their strings go as `[spec:kbdgen:req:android.metadata.strings]`
> says.

> [spec:kbdgen:req:android.metadata.strings+1]
> kbdgen never appends a string a file may already have. To set string `s`
> to `v` in a resources file, it gives the first `<string name="s">` child
> of the root the text `v` and removes any further ones, which earlier
> kbdgen versions appended on every run; with none, it appends
> `<string name="s">v</string>`.
>
> For each Android layout, kbdgen MUST:
> - set the `english_ime_name` string of `res/values/strings-appname.xml`
>   to `{displayNames.en} Keyboard`. The last layout wins. If the file has
>   no such string, generation fails with
>   `{path} has no string named english_ime_name`.
> - set `subtype_{sub}` to `{displayNames.en}` in `res/values/strings.xml`.
> - for each `displayNames` entry `(t, n)` where `res/values-{t}` existed
>   before generation, set `subtype_{sub}` to `n` in
>   `res/values-{t}/strings.xml`, creating the file if missing.
>
> The `subtype_{sub}` strings of every tag an earlier run generated
> (`[spec:kbdgen:req:android.metadata]`) or this run generates are
> kbdgen's. `res/values/strings.xml` and each `res/values-*/strings.xml`
> lose the kbdgen strings that this run does not set in them: those of a
> layout that has left the bundle, or of a display name a layout no longer
> has. Two paths that resolve to the same file count as one file
> (giellakbd-android links `values-en/strings.xml` to `values/strings.xml`);
> where both set a string, the value set first wins. A strings file in
> which kbdgen neither sets nor removes a string is not rewritten.
>
> Afterwards, for each `project.yaml` locale `l` whose `res/values-{l}`
> existed, kbdgen sets `english_ime_name` to `{locales[l].name}` in
> `res/values-{l}/strings-appname.xml`, creating the file if missing. The
> `english_ime_name` of a locale that has left `project.yaml` stays.

> [spec:kbdgen:req:android.metadata.icons+2]
> If `resources/android/icon.png` exists, kbdgen MUST run the following
> command for each density `(mdpi 48, hdpi 72, xhdpi 96, xxhdpi 144, xxxhdpi 192)`:
> `convert -resize {d}x{d} -define png:exclude-chunks=date,time <icon> res/drawable-{density}/ic_launcher_keyboard.png`.
> The define leaves out the time stamps ImageMagick would otherwise write,
> so one icon gives byte-identical files on every run.
> If `convert` cannot be started or exits non-zero, generation fails with
> an error naming the icon and the size and including convert's stderr.
> Without the icon, kbdgen logs
> `No resources/android/icon.png; keeping the app's launcher icon` and
> leaves the app's icons unchanged.

## Gradle

> [spec:kbdgen:req:android.gradle+1]
> When `targets/android.yaml` exists, kbdgen MUST write
> `{out}/repo/app/local.gradle` containing
> `ext.app = [ storeFile, keyAlias, storePassword, keyPassword, packageName, versionCode, versionName, playEmail, playCredentials ]`,
> one `key: value,` per line with four-space indent. Every value is
> double-quoted except `versionCode` (`build`).
> - `storeFile` is the canonicalised `keyStore` path with `\` doubled. It is
>   empty if `keyStore` is absent or cannot be canonicalised. A canonical
>   path that is not valid UTF-8 is an error.
> - The key alias, the passwords, `playStoreAccount` and `playStoreP12` have
>   `"`→`\"` and are empty if absent.
> - `packageId` and `version` are inserted verbatim.
> - Every `$` in the final text becomes `\$`.
>
> kbdgen then runs `gradlew assembleRelease -Dorg.gradle.jvmargs=-Xmx4096M --info --stacktrace`
> in `{out}/repo`: `cmd /C gradlew …` on Windows, elsewhere the
> canonicalised `{out}/repo/gradlew`, which MUST exist. The output is
> captured and logged only at trace level. If gradlew cannot be started or
> exits non-zero, generation fails with an error naming the command and
> including its stderr. This also happens on `target android generate`.
> Without the target file, kbdgen logs
> `No targets/android.yaml; skipping local.gradle and the Gradle build` and
> skips both.
