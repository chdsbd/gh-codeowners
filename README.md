# gh-codeowners

A CLI for [GitHub CODEOWNERS](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners) files.

- Find a file's owner.
- Count the files owned by a rule.
- Find errors in your CODEOWNERS file.

## Install

As a [GitHub CLI](https://cli.github.com) extension (recommended):

```
gh extension install chdsbd/gh-codeowners
```

## Update

```
gh extension upgrade codeowners
```

## Install with Cargo

Cargo installs the `gh-codeowners` command:

```
cargo install --git https://github.com/chdsbd/gh-codeowners
```

## Usage

```
Work with GitHub CODEOWNERS files

Usage: gh codeowners [OPTIONS] <COMMAND>

Commands:
  check  Check CODEOWNERS for problems
  list   List each rule and how many files it owns
  view   Show the rule that owns each path
  fmt    Format CODEOWNERS, like `terraform fmt`
  lsp    Run a language server for CODEOWNERS files
  help   Print this message or the help of the given subcommand(s)

Options:
      --codeowners <path>  CODEOWNERS file, or - for stdin (default: the one GitHub would use)
      --root <dir>         Repository root (default: the repository containing the current directory)
  -h, --help               Print help
  -V, --version            Print version
```

### Find a file's owner

```
gh codeowners view app.ts components/button.tsx

src/app.ts: @acme/web, from .github/CODEOWNERS:5 /src/
src/components/button.tsx: @acme/design, from .github/CODEOWNERS:6 /src/components/
```

### List rules and how many files they own

```
gh codeowners list

.github/CODEOWNERS: 7 rules, 22 files, 3 files with no owner, 2 rules owning no files

line  files  pattern
   4      1  /README.md
   5      6  /src/
   6      7  /src/components/
   7      0  /app/[id]/        no files match
   8      4  /docs/
   9      1  !secrets
  10      0  /legacy/          no files match
```

### Check CODEOWNERS for errors

```
gh codeowners check

error: `/app/[id]/` isn't a valid pattern
 --> .github/CODEOWNERS:7:1
  |
7 | /app/[id]/ @acme/web
  | ^^^^^^^^^^ both `[` and `]` must be escaped with a `\`, like `/app/\[id\]/`

warning: `!` doesn't negate a pattern on GitHub
 --> .github/CODEOWNERS:9:1
  |
9 | !secrets @acme/security
  | ^^^^^^^^ this matches files named like the rest of the pattern, but not directories
```

### Check CODEOWNERS for errors or unused rules

```
gh codeowners check --unused

error: `/apps/web/` owns no files
 --> .github/CODEOWNERS:8:1
  |
8 | /apps/web/ @acme/web
  | ^^^^^^^^^^ no files match
```

### Format CODEOWNERS

```
gh codeowners fmt
```

Formats CODEOWNERS based on `terraform fmt`'s behavior.

Each group is formatted.

```
# Frontend
/web/        @acme/web # React app
/web/legacy/ @acme/web @acme/legacy
/web/vendor/
/docs/       docs@example.com

# Backend
*.go  @acme/go
/api/ @acme/api # REST
```

Use `gh codeowners fmt --check` to error if the file isn't formatted.

Use `--align file` to line up owners across the file. Use `--spacing <n>` to change spaces before owners.

### Editor support

Install [VS Code GitHub Code Owners](https://marketplace.visualstudio.com/items?itemName=chdsbd.github-code-owners) for editor support.

## Comparison

How well gh-codeowners, and others match GitHub's behavior.

Count speed is the time to check every file in getsentry/sentry. codeowners-rs uses several cores and gh-codeowners one, so codeowners-rs takes 10× the CPU time on a Mac and 1.9× on Linux.

| Library | Language | Agrees with GitHub | Count speed (Mac) | Count speed (Linux) |
|---|---|---|---|---|
| gh-codeowners (this repository) | Rust | 4185/4185 | 0.037 s | 0.057 s |
| [codeowners-tool](https://github.com/jordonpeterson/codeowners-tool) | Go | 4049/4185 | 1.3 s (36× slower) | 1.7 s (30× slower) |
| [sbdchd/codeowners](https://github.com/sbdchd/codeowners) | Python | 4039/4185 | — | — |
| [codeowners-rs](https://crates.io/crates/codeowners-rs) | Rust | 4032/4185 | 0.054 s (1.5× slower) | 0.033 s (1.7× faster) |
| [jjmschofield/github-codeowners](https://github.com/jjmschofield/github-codeowners) | Node | 4032/4185 | 14 s (370× slower) | 27 s (470× slower) |
| [hmarr/codeowners](https://github.com/hmarr/codeowners) | Go | 4028/4185 | 0.379 s (10× slower) | 0.440 s (7.7× slower) |
| [codeowners-deadzone](https://www.npmjs.com/package/codeowners-deadzone) | Node | 4020/4185 | 69 s (1,800× slower) | 120 s (2,100× slower) |
| [snyk/github-codeowners](https://github.com/snyk/github-codeowners), via the [chdsbd/github-codeowners](https://github.com/chdsbd/github-codeowners) fork | Node | 4012/4185 | 12 s (330× slower) | 23 s (400× slower) |
| [softprops/codeowners](https://crates.io/crates/codeowners) | Rust | 3993/4185 | — | — |
| [codeowners-audit](https://github.com/watson/codeowners-audit) | Node | 3991/4185 | 1.3 s (34× slower) | 2.5 s (44× slower) |
| [codeowners-validator](https://github.com/mszostok/codeowners-validator) | Go | 3990/4185 | 0.823 s (22× slower) | 0.243 s (4.3× slower) |
| [beaugunderson/codeowners](https://github.com/beaugunderson/codeowners) | Node | 3988/4185 | 0.343 s (9.2× slower) | 0.359 s (6.3× slower) |

Where they differ:

| GitHub behavior | gh-codeowners | sbdchd | hmarr | codeowners-tool | deadzone | snyk | codeowners-rs | jjmschofield | softprops | codeowners-audit | validator | beaugunderson |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `!secrets` owns files named `secrets`, not directories | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| `!important/notes.md` owns the file with the `!` | ✓ | ✓ | ✗ | ✗ | ✗ | ✗ | ✓ | ✗ | ✓ | ✗ | ✓ | ✗ |
| `?` matches one byte, not one character | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| `**/` and `/**/` own every file | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✓ | ✗ | ✓ | ✓ | ✓ | ✓ |
| `***` skips the line | ✓ | ✗ | ✓ | ✓ | ✗ | ✗ | ✗ | ✗ | ✓ | ✗ | ✗ | ✗ |
| `{a,b}` matches literally | ✓ | ✓ | ✗ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✗ | ✓ |
| Unescaped `[` or `]` skips the line | ✓ | ✗ | ✗ | ✗ | ✓ | ✗ | ✗ | ✗ | ✗ | ✓ | ✗ | ✗ |
| `\[draft\]*` without a slash matches nothing | ✓ | ✗ | ✗ | ✗ | ✓ | ✗ | ✗ | ✗ | ✓ | ✗ | ✗ | ✗ |
| Unpaired escaped brackets match nothing | ✓ | ✗ | ✗ | ✗ | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| Escaping anything but space, tab, `#`, `[`, `]` or `\` skips the line | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✓ | ✗ | ✗ | ✗ |
| `My\ Documents/` matches the space | ✓ | ✓ | ✓ | ✓ | ✓ | ✗ | ✓ | ✗ | ✗ | ✓ | ✗ | ✓ |
| `win\\path` matches a backslash | ✓ | ✓ | ✓ | ✓ | ✗ | ✓ | ✗ | ✓ | ✗ | ✗ | ✗ | ✓ |
| Unescaped `#` starts a comment mid-pattern | ✓ | ✗ | ✓ | ✗ | ✗ | ✓ | ✓ | ✗ | ✗ | ✓ | ✗ | ✗ |
| `\#notes` matches `#notes` | ✓ | ✓ | ✗ | ✗ | ✗ | ✗ | ✓ | ✓ | ✗ | ✗ | ✗ | ✓ |
| Only spaces and tabs separate words, not a no-break space | ✓ | ✗ | ✗ | ✓ | ✗ | ✗ | ✓ | ✓ | ✗ | ✗ | ✗ | ✗ |
| Patterns are case-sensitive | ✓ | ✓ | ✓ | ✓ | ✓ | ✗ | ✓ | ✗ | ✗ | ✓ | ✓ | ✓ |
| Non-ASCII patterns like `日本語/` | ✓ | ✓ | ✗ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |


See https://github.com/chdsbd/codeowners-comparison for the full comparison.

See [`SPECIFICATION.md`](SPECIFICATION.md) for matching behavior.
