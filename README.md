# 🦀 rust_features — Rust 核心特性全景演示

一个全面展示 Rust 语言核心特性的演示程序，涵盖所有权、生命周期、模式匹配、Trait、泛型、并发等 14 大特性。

---

## 📋 环境要求

| 工具 | 最低版本 | 说明 |
|------|---------|------|
| **Rust** | 1.70+ | 编译器和工具链 |
| **Cargo** | 随 Rust 一起安装 | Rust 的包管理器和构建工具 |
| **Git** | 任意版本 | 克隆仓库用 |

---

## 🚀 快速开始（全程只需 3 步）

### 第 1 步：安装 Rust

**Windows：**
```powershell
# 下载并运行官方安装器
# 访问 https://rustup.rs 下载 rustup-init.exe，双击运行
# 或使用 PowerShell 一行命令：
winget install Rustlang.Rustup
```

**macOS / Linux：**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

安装完成后，**重新打开终端**（或重启 VS Code），验证安装：
```bash
rustc --version   # 应显示类似：rustc 1.97.1
cargo --version   # 应显示类似：cargo 1.97.1
```

> 💡 **提示**：如果 `rustc` 命令找不到，说明 PATH 未刷新。关闭终端重新打开即可。

---

### 第 2 步：克隆项目

```bash
git clone https://github.com/ln18520340281/rust_features.git
cd rust_features
```

---

### 第 3 步：编译并运行

```bash
# 编译 + 运行（首次会自动下载依赖）
cargo run

# 仅编译（检查是否通过）
cargo build

# 运行单元测试
cargo test
```

**搞定！** 🎉 你应该会看到完整的 Rust 特性演示输出。

---

## 📂 项目结构

```
rust_features/
├── Cargo.toml          # 项目配置 & 依赖清单
├── Cargo.lock          # 依赖锁定文件（保证可复现构建）
├── .gitignore          # Git 忽略规则
└── src/
    └── main.rs         # 核心演示代码（所有特性集中在此文件）
```

---

## 🧪 运行测试

```bash
cargo test
```

输出示例：
```
running 2 tests
test tests::test_pattern_match ... ok
test tests::test_task_creation ... ok

test result: ok. 2 passed; 0 failed
```

---

## 📖 程序涵盖的 Rust 特性

打开 `src/main.rs` 阅读带注释的源码，每个特性都有中英文标注：

| # | 特性 | 代码中的位置 |
|---|------|-------------|
| 1 | **所有权** — move、借用、可变借用 | `ownership_demo()` |
| 2 | **生命周期** — 编译期保证引用安全 | `lifetime_demo()` |
| 3 | **枚举 (ADT)** — 携带数据的枚举 | `enum TaskStatus` |
| 4 | **模式匹配** — match / if let / while let | `pattern_matching_demo()` |
| 5 | **Trait 系统** — 无继承的多态 | `trait Printable` |
| 6 | **泛型 + Trait Bound** — 零成本抽象 | `print_summary<T>()` |
| 7 | **错误处理** — Option & Result | `error_handling_demo()` |
| 8 | **迭代器 & 闭包** — 函数式风格 | `iterator_closure_demo()` |
| 9 | **智能指针** — Box / Arc | `smart_pointer_demo()` |
| 10 | **并发** — 线程 / Channel / Mutex | `concurrency_demo()` |
| 11 | **声明宏** — macro_rules! | `section!` 宏 |
| 12 | **类型推导** — 简洁但类型安全 | `type_inference_demo()` |
| 13 | **表达式导向** — if / match / 块 皆是表达式 | 贯穿全文 |
| 14 | **单元测试** — #[test] 内置支持 | `mod tests` |

---

## ❓ 常见问题

### Q: 运行 `cargo run` 报错 "linker not found"？

**Windows：** 需要安装 Visual Studio Build Tools 或 MinGW。
```powershell
# 推荐：安装 VS Build Tools（含 MSVC 链接器）
winget install Microsoft.VisualStudio.2022.BuildTools
```

**macOS：** 安装 Xcode Command Line Tools。
```bash
xcode-select --install
```

**Linux：** 安装 build-essential。
```bash
sudo apt install build-essential   # Debian/Ubuntu
sudo dnf install gcc gcc-c++       # Fedora
```

### Q: cargo 下载依赖很慢？

使用国内镜像加速，在 `~/.cargo/config.toml` 中添加：
```toml
[source.crates-io]
replace-with = 'ustc'

[source.ustc]
registry = 'sparse+https://mirrors.ustc.edu.cn/crates.io-index/'
```

### Q: 如何生成更详细的文档？

```bash
# 生成并打开 HTML 文档
cargo doc --open
```

---

## 📄 License

MIT
