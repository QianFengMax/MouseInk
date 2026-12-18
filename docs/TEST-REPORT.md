# MouseInk 全量功能测试报告

> 测试日期：2026-12-18
> 测试版本：本地编译（Rust 核心 + WinUI3 前端，Windows 11 ARM64）
> 测试方式：FFI 独立进程验证 + 真实鼠键注入（MI_ALLOW_INJECTED=1 自测放行）+ 向窗口发送消息（WM_HOTKEY/WM_COMMAND）验证

## 一、测试结论

全量功能测试通过，期间发现并修复 **4 个真实缺陷**，均已验证修复生效。

## 二、发现并修复的缺陷

| # | 缺陷 | 根因 | 修复 | 验证 |
|---|---|---|---|---|
| 1 | RegSet 写注册表值末尾带堆垃圾字节 | `w::wide` 已含结尾 NUL，字节数却写成 `(len+1)*2`，多写 2 字节堆垃圾 | 改为 `len*2` | ASCII/中文/多级路径写入均干净 |
| 2 | 暂停后 Ctrl+Alt+M 无法恢复 | 暂停态下所有热键被 `!is_paused()` 拦截，暂停键本身也被拦 | 首动作为 internal pause 时放行（仅恢复），其它热键仍拦截 | 暂停态按暂停键可恢复；非暂停态正常切换 |
| 3 | 截图→剪贴板为悬空位图 | `SetClipboardData` 后仍 `DeleteObject`，且瞬间占位报 1418 | 移交所有权后不再删除 + Open→Empty→Set 重试 | 区域截图→剪贴板位图 450×299 有效可读 |
| 4 | 画中画关闭时崩溃(0xc0000005) | `SetWindowLongW` 把 64 位状态指针截断成 32 位，销毁时解引用野指针 | 改 `SetWindowLongPtrW/GetWindowLongPtrW`（贴图窗口早已用 Ptr 版） | PiP 创建+右键关闭，进程存活不崩溃 |

## 三、已通过的功能项

### 手势识别（recognizer）
- UP / DOWN / LEFT / RIGHT 四方向（conf 1.00）
- 四条斜线：`\ UP`（左上）、`\ DOWN`（右下）、`/ UP`（右上）、`/ DOWN`（左下）
- L 形四向：DOWN-RIGHT / UP-LEFT / DOWN-LEFT / UP-RIGHT
- 带噪声容错识别（UP 噪声下 conf 0.95）

### 手势真实执行链路（注入拖拽 → 钩子 → 识别 → 动作）
- UP → Ctrl+C 复制、DOWN → Ctrl+V 粘贴
- RIGHT → Forward、LEFT → Back
- DOWN-RIGHT → Window Close（成功关闭记事本）
- 轨迹绘制、OSD 显示正常

### 动作执行器（actions）
- 算法：b64encode/b64decode、md5、sha1、sha256、urlencode/urldecode、`%clipboard%` 展开、多动作链
- 剪贴板：SetClipboard / GetClipboard（Stick 贴图验证）
- RegSet：写/删/多级路径（修复后）
- Execute：启动 mspaint 成功
- PostMessage：WM_SYSCOMMAND 最大化生效
- Window：Center（精确居中）、Maximize/Minimize、Close、HideTray（成功隐藏）
- SetBrightness：UP/DOWN/DEFAULT 逻辑 + **真实硬件亮度 55%→60%→55%**
- Internal：Pause（含恢复）、print/showtips（OSD 横幅）、Exit（干净退出）

### 快捷键 & 输入增强
- 全局热键分发（WM_HOTKEY → 执行对应动作）
- Alt+中键拖动移窗（精确位移 156,120）
- Alt+滚轮音量（VolumeUp/Down）
- 右键按住+滚轮快切（WheelSwitch → Ctrl+PgUp/PgDn）
- 快速复制 AutoClip（拖选自动 Ctrl+C NOACTIVATE）
- 快速粘贴 FastPaste（左键+右键 → Ctrl+V NOACTIVATE）

### 边缘滚动 & 触发角
- WheelEdge 左边缘 → 音量、右边缘 → 亮度（**真实 55→65**）
- WheelEdge PressActions（中键按下）；触发角 → OSD 横幅

### 截图族（snapshot）
- 区域选择覆盖层弹出 + 拖选 + **→ 剪贴板位图（450×299 有效）**
- 贴图 Stick（悬浮窗口，带 alpha）
- 画中画 PiP（DWM 缩略图窗口，创建+右键关闭不崩溃，修复后）
- 剪贴板位图 → Stick

### OCR（ocr）
- 截图 PNG → 宿主 Windows.Media.Ocr → 回填剪贴板（识别 "Hello Mouselnk 123"，管线正确）

### 设置界面（WinUI3）
- 主窗口：Mica 背景、暗色标题栏、内容延伸到标题栏（仿 Win11 设置）
- 10 个导航页全部正常渲染：快速开关、排除列表、鼠标手势（含子项）、边缘滚动、触发角、快捷菜单、全局热键、按键回显、多语言、版本
- UI 开关切换 → 写回配置生效
- 关闭窗口 = 隐藏到托盘（不销毁进程）、可重新打开
- 全局热键页、边缘滚动页内容正确

### 托盘 & 系统集成
- 托盘菜单：设置 / 暂停恢复 / 重载配置 / 开机启动 / 退出
- 开机启动 toggle（写/删 Run 键，带引号路径）
- 配置热重载
- 大写锁定提示（OSD 蓝色 A 提示）
- CapsUnlock 30 秒自动解锁（验证通过）
- 排除列表 Excludes（notepad.exe 加入后手势 bypass=true）
- 忽略全屏 IgnoreFullScreen（全屏程序手势 bypass=true）

## 四、测试中确认但需真实交互/外部依赖、未做自动化断言的项目
- GetClipboard ToFile / 截图 ToFile（弹保存对话框，需人工确认路径）
- 二维码算法（依赖 api.qrserver.com 外网）
- QuickJump 快速跳转（需文件打开/保存对话框）
- Explorer select（shell API 已代码核对，未弹出新窗口）
- TurnOffMonitor（会关显示器，不适合自动化）
- 中文输入法状态提示（需真实 IME 切换）

## 五、测试环境
- Windows 11 专业版 ARM64，屏幕 1524×1016（物理），150% 缩放
- 编译：本地 build-local.ps1，0 警告 0 错误，增量 ~6s（Rust）/ 完整 ~27s
- 进程内存约 157MB
