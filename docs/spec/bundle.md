# Bundle model

A `.kbdgen` bundle is the directory every `kbdgen` command reads. This
document pins how it is loaded and how `kbdgen fetch` pulls layouts in from
dependency bundles.

## Structure

> [spec:kbdgen:def:bundle.structure+1]
> A bundle is a directory, conventionally `<name>.kbdgen`, holding
> `project.yaml` and the directories `layouts/`, `targets/` and `resources/`.
> Loading canonicalises the path, then reads those four in that order; any
> missing or unreadable one aborts with an I/O error (for `project.yaml` the
> error names the bundle path), except that a missing `resources/` is the
> same as an empty one, since git keeps no empty directory. The bundle name is the file stem of the
> canonical path (`sme.kbdgen` → `sme`). In `layouts/` and `targets/` only
> regular files with extension exactly `yaml` are read; others (including
> `.yml`) are skipped. An optional `projects/` directory is ignored by loading;
> `kbdgen fetch` fills it and the iOS generator reads it.

> [spec:kbdgen:def:bundle.project]
> `project.yaml` is a mapping with required `locales`, `author`, `copyright`,
> `email`, `organisation` and optional `dependencies` (default empty); unknown
> fields are ignored and any scalar is accepted as a string. `locales` is an
> ordered map from locale string to {`name`, `description`}, both required.
> `dependencies` is an ordered map from dependency id to {`url` (GitHub
> `owner/repo`), `layouts` (list of tags), optional `branch`}.

### Target files

> [spec:kbdgen:req:bundle.structure.targets+6]
> A file in `targets/` is recognised by its stem, exactly `windows`, `ios`,
> `macos`, `chromeos`, `linux` or `android`; `chrome`, as bundles written for
> kbdgen 2 name it, configures ChromeOS too, and having both `chrome` and
> `chromeos` fails loading with an error naming the files. Other stems are
> warned about and ignored.
> An absent file leaves the target unconfigured; a parse failure aborts
> loading; unknown fields are ignored. The exception is `windows` with a
> top-level `shiftLock`, `lrmRlm` or `keyNames`: these are keyboard options
> of each layout (`ldml.yaml.targets`), not build settings, so loading
> fails with an error naming the field and `targets.windows.<field>` of a
> v4 layout file.
>
> | File | Required | Optional |
> |---|---|---|
> | `windows` | `appName` `version` `url` `uuid` `build` | — |
> | `macos` | `codeSignId` `packageId` `bundleName` `version` `build` | — |
> | `ios` | `packageId` `bundleName` `version`, `build` (unsigned int) | `codeSignId` `teamId` `provisioningProfileId` `sentryDsn` `appStoreKeyJson` `matchGitUrl` `matchPassword` `fastlaneUser` `fastlanePassword` `proofingChannel` |
> | `chromeos` | `appId` `build` `version` | — |
> | `linux` | `packageId` `layoutPrefix` `version` | — |
> | `android` | `packageId` `version`, `build` (unsigned int) | `keyStore` `keyAlias` `playStoreAccount` `playStoreP12` `storePassword` `keyPassword` `proofingChannel` |
>
> Windows `version` and `build` form the layout DLLs' file version
> (`kbdl.resources`); `appName`, `url` and `uuid` are required but unused.
> Linux `packageId` and `layoutPrefix` name the Linux output, whose build
> checks their shape (`linux.ids`). `proofingChannel` is described in
> `bundle.structure.targets.proofing-channel`. Other fields are strings.
> `windows`, `macos`, `chromeos` and `linux` accept any scalar as a string
> (`version: 1.0` → `"1.0"`); `ios` and `android` are parsed via a YAML
> value, so their strings MUST be YAML strings and their top level MUST be a
> mapping, else loading fails with an error naming the file.

> [spec:kbdgen:req:bundle.structure.targets.proofing-channel]
> `proofingChannel` in `ios.yaml` and `android.yaml` names the Pahkat channel
> the app installs its keyboards' proofing packages (`layout.proofing`) from:
> `stable`, `testing` or `dev`, spelled exactly so. Without it, or without the
> target file, the channel is `stable`. Any other value MUST fail loading with
> an error naming the file, the field and the three channels. The channel
> reaches the iOS app's and every keyboard's `Info.plist`
> (`xcode.targets.hosting-app`, `xcode.targets.keyboard-plist`) and the
> Android layout JSON (`android.transforms`).

> [spec:kbdgen:req:bundle.structure.targets.env+1]
> When `ios.yaml` or `android.yaml` exists, each variable below that is set
> to valid Unicode (empty included) MUST replace the named top-level field
> with its value as a YAML string; unset variables leave the file value.
>
> | Target | Variable → field |
> |---|---|
> | iOS | `MATCH_GIT_URL`→`matchGitUrl`, `MATCH_PASSWORD`→`matchPassword`, `PRODUCE_USERNAME`→`fastlaneUser`, `FASTLANE_USER`→`fastlaneUser`, `FASTLANE_PASSWORD`→`fastlanePassword`, `APP_STORE_KEY_JSON`→`appStoreKeyJson`, `TEAM_ID`→`teamId`, `CODE_SIGN_ID`→`codeSignId` |
> | Android | `ANDROID_KEYSTORE`→`keyStore`, `ANDROID_KEYALIAS`→`keyAlias`, `PLAY_STORE_ACCOUNT`→`playStoreAccount`, `PLAY_STORE_P12`→`playStoreP12`, `STORE_PW`→`storePassword`, `KEY_PW`→`keyPassword` |
>
> Overrides apply in the table's order with `PRODUCE_USERNAME` before
> `FASTLANE_USER`, so with both set `FASTLANE_USER` wins.

## Layouts

> [spec:kbdgen:req:bundle.layouts+2]
> Each `layouts/*.yaml` stem MUST be a well-formed BCP 47 tag (normalised,
> `se-fi` → `se-FI`), else loading fails with `InvalidLanguageTag`. The file's
> top level MUST be a mapping, else (empty files included) loading fails with
> an error naming the file; the tag is inserted as `languageTag` and the
> value deserialised as a layout. A `decimal` other than `.` or `,` is
> replaced by `.` with a warning naming the layout. Files are loaded in ascending byte-wise
> file-name order; the first failing layout aborts loading, and when two
> stems normalise to the same tag the later file replaces the earlier.
> Layouts MUST be iterated in "bundle layout order": ascending by the
> normalised tag's string form, compared byte-wise (`se` < `se-FI` < `sma` <
> `sme`), identically on every run.

> [spec:kbdgen:req:bundle.layouts.autonym]
> A layout's `displayNames` MUST contain the autonym: an entry keyed by the
> primary language subtag of its tag (`se` for `se-FI`); an entry under the
> full tag alone does not count. Keys compare as normalised tags. Otherwise
> loading fails with `MissingMandatoryDisplayName` naming the tag.

## Resources

> [spec:kbdgen:def:bundle.resources+3]
> `resources/` holds per-target subdirectories named exactly `macos`, `ios`,
> `chromeos` (or `chrome`, as bundles written for kbdgen 2 name it; having
> both is an error) and `android`; other subdirectories are warned about and
> ignored, plain files are ignored, and a recognised directory that cannot be
> read fails loading. For `macos`, `ios` and `chromeos`, a file named
> `icon.<ext>` (`icon.png`) is the target's default icon and a file named
> `icon.<tag>.<ext>` (`icon.se.png`) is the icon of the layouts tagged
> `<tag>`; the extension is the last `.`-separated segment. A `<tag>` that
> is not a well-formed language tag (`icon.se_FI.png`), or two files for the
> same tag or for the default, fail loading with an error naming the files.
> An `icon.*` entry that is not a file, such as a link to a missing file, is
> warned about and ignored.
> iOS and ChromeOS use only the default icon. For `android` the only resource is
> `icon.png`, if present.

## Fetch

> [spec:kbdgen:req:bundle.fetch+1]
> `kbdgen fetch` loads the bundle, creates `<bundle>/layouts/` and
> `<bundle>/projects/`, then for each dependency in order (branch defaulting
> to `main`) MUST download `https://github.com/{url}/archive/{branch}.zip`,
> extract it to a temporary directory and use `{repo}-{branch'}/{id}.kbdgen`
> as the source, where `repo` is the second `/`-segment of `url` and
> `branch'` has `/` replaced by `-`. A `url` without a `/` fails before
> anything is downloaded, with an error naming the dependency; a failed
> request or a non-success HTTP status fails naming the dependency and the
> URL, and a body that is not a zip archive fails likewise. For each listed layout `L` it copies
> `layouts/L.yaml` to `<bundle>/layouts/L.yaml` and the source `project.yaml`
> to `<bundle>/projects/L.yaml`, overwriting. Any error aborts; earlier copies
> remain.
