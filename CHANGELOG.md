# Changelog

## Unreleased

### Added

- Implement real LUKS disk-encryption management (2026-12-07, `d8f1c5a`)
- Add persistent store and CLI over the component model (2026-12-06, `f5fd7be`)

### Fixed

- support LUKS1 Cipher name field and replace dummy test with AAA tests (2026-12-19, `f043d8d`)
- --help prints usage to stdout and exits 0 (2026-12-15, `8ebd6af`)

### Changed

- Delegate LUKS management to system cryptsetup (2026-12-06, `bed77cc`)
