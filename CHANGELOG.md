# Changelog

All notable changes to Kilo Desktop will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Comprehensive E2E test infrastructure with Playwright
- Rust unit tests covering all core functionality (10 tests)
- Pre-release validation script (`pre-release.ps1`)
- Automated testing in CI/CD pipeline
- Cross-platform test execution (Windows, macOS, Linux)
- Test documentation in `TESTING.md`
- E2E implementation summary in `E2E_IMPLEMENTATION.md`

### Changed
- Improved kilo executable detection with fallback to npx
- Enhanced error handling for missing kilo binary
- Updated release process to require passing tests
- README now includes comprehensive testing section

### Infrastructure
- GitHub Actions workflow for continuous testing
- Release workflow now blocks on test failures
- Test result artifacts uploaded on failure
- Pre-release npm script enforces local testing

### Testing
- 10 Rust unit tests (all passing)
- 7+ E2E test scenarios
- UI smoke tests
- Workspace management tests
- Provider management tests
- Error handling tests
- Loading state tests

### Fixed
- Kilo executable path resolution on Windows
- Password generation using secure random
- Port extraction from kilo serve output
- PathBuf import in local workspace manager
- Provider config test field references

## [0.1.0] - 2026-12-08

### Added
- Initial Tauri 2.3 desktop application
- Svelte 5 frontend with modern design system
- Rust backend with async runtime
- Local workspace management
- Remote server connectivity framework
- Secure credential storage with OS keyring
- SSH support (password, key, and agent authentication)
- AI provider configuration system
- SQLite database for state persistence

### Infrastructure
- GitHub Actions workflow for automated releases
- Multi-platform builds (Windows, macOS, Linux)
- NSIS and MSI installers for Windows
- DMG installers for macOS
- AppImage and .deb packages for Linux

## [0.1.0] - 2026-12-08

### Added
- Initial release
- Project foundation and architecture
- Development environment setup
