# Contributing to Kilo Desktop

First off, thank you for considering contributing to Kilo Desktop! It's people like you that make this tool better for everyone.

## 📋 Table of Contents

- [Code of Conduct](#code-of-conduct)
- [How Can I Contribute?](#how-can-i-contribute)
- [Development Setup](#development-setup)
- [Pull Request Process](#pull-request-process)
- [Coding Standards](#coding-standards)
- [Testing Requirements](#testing-requirements)
- [Documentation](#documentation)

## Code of Conduct

This project adheres to a code of conduct. By participating, you are expected to uphold this code. Please be respectful, inclusive, and considerate in all interactions.

### Our Standards

- ✅ Be respectful and welcoming
- ✅ Accept constructive criticism gracefully
- ✅ Focus on what's best for the community
- ✅ Show empathy towards others

- ❌ No harassment or trolling
- ❌ No personal attacks
- ❌ No publishing others' private information

## How Can I Contribute?

### 🐛 Reporting Bugs

Before creating bug reports, please check the [issue tracker](https://github.com/moeelbadri/kilo-tauri/issues) to avoid duplicates.

**When filing a bug report, include:**

- **Summary**: Clear and descriptive title
- **Environment**: OS, version, Kilo Desktop version
- **Steps to reproduce**: Numbered list of exact steps
- **Expected behavior**: What you expected to happen
- **Actual behavior**: What actually happened
- **Screenshots**: If applicable
- **Logs**: Relevant error messages or logs

**Use the bug report template:**
```markdown
## Description
A clear description of the bug.

## To Reproduce
1. Go to '...'
2. Click on '...'
3. See error

## Expected Behavior
What should happen.

## Screenshots
If applicable.

## Environment
- OS: [e.g., Windows 11]
- Version: [e.g., 0.1.0]
```

### ✨ Suggesting Features

Feature requests are welcome! Before submitting:

1. Check if it's already been suggested
2. Explain the problem it solves
3. Describe the proposed solution
4. Consider alternative solutions

**Use the feature request template:**
```markdown
## Problem
What problem does this solve?

## Proposed Solution
How should this work?

## Alternatives
What other solutions did you consider?

## Additional Context
Any mockups, examples, or references.
```

### 📝 Improving Documentation

Documentation improvements are always appreciated:

- Fix typos or clarify explanations
- Add examples or tutorials
- Improve API documentation
- Translate documentation

### 💻 Code Contributions

Ready to contribute code? Great!

## Development Setup

### Prerequisites

```bash
# Required
- Rust 1.70+
- Node.js 20+ or Bun
- Git

# Platform-specific
- Windows: Visual Studio 2022 with C++ tools
- macOS: Xcode Command Line Tools  
- Linux: webkit2gtk-4.1, libappindicator3, librsvg2
```

### Fork and Clone

```bash
# Fork the repository on GitHub first, then:

git clone https://github.com/YOUR-USERNAME/kilo-tauri.git
cd kilo-tauri

# Add upstream remote
git remote add upstream https://github.com/moeelbadri/kilo-tauri.git
```

### Install Dependencies

```bash
npm install --legacy-peer-deps
```

### Run Development Server

```bash
npm run tauri:dev
```

### Run Tests

```bash
# All tests
npm test

# Rust only
npm run test:rust

# E2E only
npm run test:e2e

# E2E with UI
npm run test:e2e:ui
```

## Pull Request Process

### 1. Create a Branch

```bash
# Update your fork
git checkout main
git pull upstream main

# Create feature branch
git checkout -b feature/your-feature-name

# Or for bugs
git checkout -b fix/bug-description
```

### 2. Make Your Changes

- Write clear, concise commit messages
- Follow the coding standards
- Add tests for new features
- Update documentation as needed

### 3. Test Your Changes

```bash
# Run all tests - REQUIRED
npm test

# Run pre-release checks
./pre-release.ps1
```

**⚠️ All tests must pass before submitting a PR**

### 4. Commit Your Changes

```bash
# Stage your changes
git add .

# Commit with descriptive message
git commit -m "feat: add workspace templates feature"

# Or for bugs
git commit -m "fix: resolve port detection issue on Windows"
```

**Commit message format:**
```
<type>: <description>

[optional body]

[optional footer]
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation only
- `style`: Code style (formatting, no logic change)
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

### 5. Push and Create PR

```bash
# Push to your fork
git push origin feature/your-feature-name
```

Then open a Pull Request on GitHub with:

- **Title**: Clear, descriptive summary
- **Description**: What and why
- **Related Issues**: Link any related issues
- **Screenshots**: For UI changes
- **Testing**: How you tested it
- **Checklist**: Complete the PR checklist

**PR Template:**
```markdown
## Description
Brief description of changes.

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Breaking change
- [ ] Documentation update

## Testing
- [ ] All tests pass (`npm test`)
- [ ] Added new tests
- [ ] Tested on [OS]

## Checklist
- [ ] Code follows style guidelines
- [ ] Self-reviewed my code
- [ ] Commented complex code
- [ ] Updated documentation
- [ ] No new warnings
```

### 6. Code Review

- Respond to feedback promptly
- Make requested changes
- Keep the conversation constructive
- Be patient - reviews take time

### 7. Merge

Once approved:
- Squash commits if requested
- Maintainer will merge your PR
- Delete your branch after merge

## Coding Standards

### Rust

```rust
// Use meaningful names
fn calculate_port_from_output(line: &str) -> Option<u16> {
    // Comment complex logic
    // ...
}

// Add error context
.map_err(|e| KiloError::ProcessSpawnError(
    format!("Failed to spawn kilo: {}", e)
))?;

// Write tests
#[tokio::test]
async fn test_workspace_creation() {
    // ...
}
```

**Standards:**
- Follow `rustfmt` formatting
- Run `cargo clippy` and fix warnings
- Add documentation comments (`///`)
- Write unit tests for new functions
- Use meaningful variable names
- Handle errors properly

### TypeScript/JavaScript

```typescript
// Use TypeScript types
interface WorkspaceConfig {
  path: string;
  port: number;
}

// Use async/await
async function openWorkspace(path: string): Promise<void> {
  // ...
}

// Comment non-obvious code
// Wait for kilo server to be ready before continuing
await waitForReady(workspace);
```

**Standards:**
- Use TypeScript
- Follow ESLint rules
- Use meaningful names
- Add JSDoc comments
- Write E2E tests for UI changes

### Svelte

```svelte
<script lang="ts">
  // Use $state for reactivity
  let workspaces: Workspace[] = $state([]);
  
  // Destructure props clearly
  interface Props {
    workspace: Workspace;
  }
  
  let { workspace }: Props = $props();
</script>

<!-- Semantic HTML -->
<main>
  <section class="workspaces">
    <!-- Clear structure -->
  </section>
</main>

<style>
  /* Scoped styles */
  .workspaces {
    /* Clear naming */
  }
</style>
```

## Testing Requirements

**All PRs must include tests.**

### When to Add Tests

- ✅ New features - Add unit + E2E tests
- ✅ Bug fixes - Add regression test
- ✅ Refactoring - Ensure existing tests pass
- ✅ API changes - Update relevant tests

### Running Tests Locally

```bash
# Before submitting PR
npm test

# Or use pre-release script
./pre-release.ps1
```

### Writing Tests

**Rust unit tests:**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature() {
        // Arrange
        let input = "test";
        
        // Act
        let result = my_function(input);
        
        // Assert
        assert_eq!(result, expected);
    }
}
```

**E2E tests:**
```typescript
test('should open workspace', async ({ page }) => {
  // Arrange
  await page.goto('/');
  
  // Act
  await page.click('button:has-text("Open Workspace")');
  
  // Assert
  await expect(page.locator('.workspace')).toBeVisible();
});
```

## Documentation

Update documentation for:

- New features
- Changed behavior
- New configuration options
- API changes

**Documentation locations:**
- `README.md` - Overview and quick start
- `docs/` - Detailed guides
- `TESTING.md` - Testing guide
- `CHANGELOG.md` - Version history
- Code comments - Complex logic

## Questions?

- 💬 [Open a Discussion](https://github.com/moeelbadri/kilo-tauri/discussions)
- 📧 Ask in your PR
- 🐛 [Check existing issues](https://github.com/moeelbadri/kilo-tauri/issues)

## Recognition

Contributors will be:
- Listed in [Contributors](https://github.com/moeelbadri/kilo-tauri/graphs/contributors)
- Mentioned in release notes
- Added to CONTRIBUTORS.md

## Thank You!

Your contributions make Kilo Desktop better for everyone. We appreciate your time and effort!

---

<div align="center">

**Happy Contributing! 🎉**

[Code of Conduct](#code-of-conduct) • [Documentation](./docs/README.md) • [Issues](https://github.com/moeelbadri/kilo-tauri/issues)

</div>
