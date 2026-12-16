# MouseInk — WinUI 3 + Rust 重写版

以原生 WinUI 3（C#/XAML）做界面、Rust 做核心引擎，重写 [MouseInc](https://github.com/shuax/MouseInc) 的全部功能。

原版本体仓库已下线；功能规格以 Shuax 的 MouseInc.Settings 仓库中 docs 为准（见 `docs/SPEC.md`）。

## 架构

| 层 | 技术 | 职责 |
|---|---|---|
| UI | C# / WinUI 3 (Windows App SDK, unpackaged) | 设置面板、托盘、截图/贴图/OCR 等交互 |
| Core | Rust cdylib (FFI C ABI) | 低级鼠标钩子、手势识别、配置解析、轨迹绘制、动作分发 |

FFI 契约见 `docs/FFI.md`。

## 阶段

- **阶段 1 ✅ 已编译通过**：工程骨架 + 配置解析 + 鼠标钩子 + 手势识别 + 轨迹绘制 + 动作分发框架 + SendKeys/Execute/Window/Clipboard/Algorithm 子集 + 设置界面。GitHub Actions x64/arm64 双架构均成功产出 DLL 与 exe。
- **阶段 2**：截图/HQ 截图/贴图/画中画/OCR、边缘滚动、触发角、复制增强、按键回显
- **阶段 3**：可视化手势编辑器、多语言、逐项行为对齐

## 构建

GitHub Actions（Windows runner 自带 MSVC/Windows SDK/.NET），push 到 main 自动触发。本地若具备工具链：

```powershell
cargo build --release --manifest-path crates/mouseink-core/Cargo.toml
dotnet build app/MouseInk.App/MouseInk.App.csproj -c Release -p:Platform=x64
```

## 配置兼容

读写 `%APPDATA%\MouseInk\MouseInc.json`，与原版配置结构兼容。
