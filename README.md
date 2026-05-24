# 🛡️ Berean Lint

![License](https://img.shields.io/badge/License-Grace%20Public%20License-blue)
![Fellowship](https://img.shields.io/badge/Fellowship-Koinonia-success)

> *"Now the Berean Jews were of more noble character than the Thessalonians, for they received the message with great eagerness and examined the AST every day to see if these things were so."* — Acts 17:11 (Paraphrased for Engineers)

## 📖 Overview

Standard linters (ESLint, Pylint, Rubocop) optimize for syntax, performance, and style. **`berean-lint`** optimizes for *sanctification*. 

Built for the spiritually serious and culturally astute engineer, `berean-lint` traverses your Abstract Syntax Tree (AST) to identify technical debt, unequal yoking, and unholy variable naming conventions before they ever reach the CI/CD pipeline. It is the only static analysis tool designed to help your codebase embody the love and grace of the gospel.

## ✨ Core Redemptive Features

### 1. Lexical Sanctification (Aggressive Naming Detection)
Scans your function declarations and flags violent or overly aggressive terminology, suggesting redemptive alternatives.
*   `kill_process()` ➡️ *Warning: Lacks grace. Consider `transition_process_to_father()`.*
*   `abort_request()` ➡️ *Warning: Unforgiving. Consider `release_request()`.*
*   `master/slave_db` ➡️ *Warning: Culturally tone-deaf. Refactoring to `primary/replica` is culturally astute but historically lazy. Consider `sender/receiver`.*

### 2. Covenantal Dependency Scanning (Unequal Yoking)
Parses your `package.json`, `go.mod`, and `requirements.txt` to ensure you are not unequally yoked with unbelieving dependencies.
*   Flags viral licenses (e.g., GPL) that threaten your proprietary startup's Kingdom ROI.
*   Warns against importing `left-pad` from maintainers with a documented history of ungracious Twitter behavior.

### 3. Babel Detection (Architecture Pride)
Analyzes your project structure. If you have more than 15 microservices for a simple CRUD app, `berean-lint` throws a `BabelError`: 
*   *"You are building a tower to the heavens. Consolidate into a monolith and walk humbly with your DevOps."*

### 4. Idolatry & Golden Calves
Flags hardcoded API keys, magic numbers, and overly complex React hooks that the team has begun to worship instead of documenting.

## 🚀 Quick Start

Install via your preferred package manager:

```bash
# Rust
cargo add berean-lint --features="spiritual-warfare"
```

## 🖥️ Example Terminal Output

```
$ berean-lint src/
Scanning AST... 📖

src/api/controllers.js
  42:15  warn   Lexical Sanctification: 'terminate_session' lacks grace. 
                Did you mean 'gracefully_release_session'?  (rule: no-violent-verbs)
  88:04  error  Idolatry: Magic number '42' used without a biblical citation. (rule: no-magic-numbers)

package.json
  12:05  error  Unequal Yoking: Dependency 'evil-corp-analytics' is GPL v3. 
                Repent and use an MIT-licensed alternative. (rule: covenantal-deps)

✖ 3 problems (2 errors, 1 warning)
🙏 Run `berean-lint --repent` to automatically fix 1 issue.
```

## 💰 Leveraging Philanthropic Capital (Why Sponsor?)

As a seed-stage open-source venture, we are seeking $50k in impact grant funding to build the **Berean AI Co-Pilot**. This will allow us to automatically rewrite your spaghetti code into pure, functional monads while softly playing acoustic renditions of *Be Thou My Vision* from your terminal speakers. 

If you are a high-capacity founder or philanthropist, sponsor this repo to help us disciple the next generation of Full-Stack Kingdom Entrepreneurs.

## 🤝 Contributing

Please read our [CONTRIBUTING.md](./CONTRIBUTING.md) before submitting a PR. 
*   **Code Review:** Pull Requests must be reviewed and approved by at least two Elders (Maintainers).
*   **Git History:** Do not `rebase` or force-push. We believe in the historical reliability of the commit log.
*   **Sign-offs:** All commits must be signed off using `git commit -s` (The Seal of the Spirit).

## 📜 License

This project is licensed under the **Grace Public License (GPL-Grace)** - see the [LICENSE](./LICENSE) file for details. (Spoiler: It basically means you can do whatever you want with it, just don't charge money for it and please credit the Author of all creation).