<!-- LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。转载请注明出处：https://letrecovery.net -->
# Contributing

LetRecovery is a high-privilege Windows disk tool. Compatibility, recovery,
and prevention of wrong-disk writes take priority over refactoring speed⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣.

Ongoing project maintenance is coordinated by
[hwyyds-skidder-team](https://github.com/hwyyds-skidder-team).

## Who can commit

为了保护版权，本仓库已关闭 Pull Request，只有 Collaborator 可以提交代码。发现问题或有建议，请提 Issue⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

To keep the copyright with the project, pull requests are closed and only
collaborators can commit. Everyone is welcome to report bugs and suggest
features through [issues](https://github.com/NORMAL-EX/LetRecovery/issues).
Please describe the problem and the result you expect; do not paste patches or
code you want merged. Report unauthorized sales and counterfeit versions as
described in [docs/COPYRIGHT.md](docs/COPYRIGHT.md).

The rest of this document is for collaborators, and for anyone building or
modifying LetRecovery for their own use under the [LICENSE](LICENSE).

## Development environment

- Rust 1.88 or newer; CI uses Rust 1.88.0.
- Visual Studio Build Tools 2022 with Desktop development with C++ and a
  Windows 10/11 SDK.
- Build from the committed `Cargo.lock`; do not regenerate it without a real
  dependency change.
- CI sets `SOURCE_DATE_EPOCH` to the checked-out commit timestamp. Set the same
  value locally when reproducing a release binary; without it, local builds
  retain the historical behavior of using the current UTC date as file version.

## Required checks

Double-click `check.cmd` to format the code and run every check below; the result is one zip in
`check-results`. To run them one by one from the repository root:

```text
cargo fmt --all --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked --features "LetRecovery/non-elevated-tests,letrecovery-pe/non-elevated-tests" -- -D warnings -A clippy::uninlined_format_args
cargo test --workspace --no-run --locked --features "LetRecovery/non-elevated-tests,letrecovery-pe/non-elevated-tests"
cargo test -p lr-core --locked
cargo test -p letrecovery-pe --locked --features non-elevated-tests
cargo test -p LetRecovery --locked --features non-elevated-tests
cargo test -p letrecovery-setup --locked
```

The endpoint feature `non-elevated-tests` changes only non-release test/debug
manifests from `requireAdministrator` to `asInvoker`, so CI can launch the test
harness without a UAC prompt. Both endpoint build scripts reject this feature
in release builds. Tests that inspect a real Windows installation or host disk
state must be marked `#[ignore]` with a reason and run manually only in a
disposable VM. CI must not use `--ignored`.

Record environment-specific blockers accurately. A command that could not run
is not a passing test⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣.

## Destructive-operation rule

Automated tests and CI must never execute real `format`, DiskPart, DISM writes,
BCD changes, partition changes, registry injection, reboot, or disk-image
restore operations. Test command construction and policy with pure functions,
mocks, temporary regular files, or dry-run adapters. Hardware and VM validation
must use disposable images and dedicated test disks outside the automated test
suite.

## Change discipline

- Keep behavior-compatible changes small and reviewable.
- Validate drive letters, filesystem names, labels, URLs, and server-provided
  paths before they reach operating-system commands.
- Invoke programs directly with separate arguments whenever possible. A shell
  wrapper requires an explicit compatibility reason and stricter validation.
- Route new process execution through `lr_core::command::CommandRequest` and a
  `CommandExecutor`. Exercise destructive command paths with
  `DryRunCommandExecutor`; never spawn the real tool from a unit test.
- Preserve both normal-system and WinPE behavior unless the change explicitly
  targets one environment.
- Add translations for new visible Chinese strings to all five files in
  `assets/release/lang` (`en-US`, `ja-JP`, `ko-KR`, `fr-FR`, `de-DE`). Tests fail
  when one is missing. Traditional Chinese is converted automatically.
- Update `docs/THIRD_PARTY_BINARIES.md` and the retained upstream license files
  whenever a bundled binary changes.

Code committed by collaborators is licensed under the repository's
[LetRecovery License (Apache License 2.0 with additional terms)](LICENSE).

---

© 2026-present LetRecovery Team (Cloud-PE Dev.)
