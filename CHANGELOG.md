# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.4.1 - 2026-12-20

### Changed

- Count files several times faster in repositories with many rules, by looking up plain paths and only testing the wildcard rules that could match in each directory (#46).

### Fixed

- Only split lines on spaces and tabs, like GitHub. Other whitespace, like a no-break space, is part of a pattern or owner (#45).

## 0.4.0 - 2026-11-10

### Added

- Add `fmt --align group|file` and `--spacing`. `--align file` formats like the VS Code extension did before 5.1.0 (#43).
- Add the language server setting `format` for `align` and `spacing` (#43).

## 0.3.0 - 2026-11-09

### Added

- Add `fmt` to format CODEOWNERS like `terraform fmt` (#40).
- Add formatting to the language server (#40).

### Changed

- Move `--json` from global option to commands that support it:  `check`, `list` and `view` (#40).

## 0.2.0 - 2026-11-08

### Added

- Add quick fixes for invalid patterns like escaping `[` and `]` (#39).

### Changed

- Remove duplicate diagnostics for rules that own no files (#39).

## 0.1.0 - 2026-11-08

- Initial release.
