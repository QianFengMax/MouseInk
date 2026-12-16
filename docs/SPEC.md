# MouseInc 功能规格（重写目标）

来源：https://github.com/shuax/MouseInc.Settings 的 docs/{feature,config,action}.md。原版本体仓库已下线。

## 1. 程序形态
- 单 exe，托盘常驻；双击托盘打开设置，右键菜单含开机启动、设置、暂停、退出
- 配置文件 `MouseInc.json`，不存在时释放默认配置
- 编码 UTF-8 / Unicode；通知右下角 3 秒消失
- 多语言：简体 / 繁体 / 英文，`Language: auto|zh-CN|...`

## 2. 核心增强功能
| 功能 | 配置项 | 说明 |
|---|---|---|
| 鼠标手势 | MouseGesture | 按住右键移动，松开按轨迹执行动作 |
| 滚轮切换 | MouseGesture.WheelSwitch | 按住右键滚滚轮 → WheelSwitchUp/Down |
| 全局热键 | Hotkeys | 修饰键+普通键绑定动作序列 |
| 边缘滚动 | WheelEdge | 四边 Up/Down/Press 动作 |
| 触发角 | HotCorner | 四角 Actions |
| 复制增强 | ClipboardManager | 0.5 秒内两次 Ctrl+C 弹菜单 |
| 按键回显 | Keycast | 屏幕显示按键 |
| Alt 拖窗 | AltDrag | Alt+左键拖动移动窗口 |
| Alt 音量 | WheelAltControl | Alt+滚轮调音量 |
| 快速复制粘贴 | AutoClip / FastPaste | 选中自动复制 / 左键按右键粘贴 |
| 滚轮穿透 | WheelThrough | — |
| 自然滚动 | WheelNatural | 反转滚轮方向 |
| 大写锁定提示 | CapsLockLed | 右上角显示状态 |
| 自动解锁大写 | CapsUnlock | 30 秒后关闭 CapsLock |
| 排除列表 | Excludes | 指定 exe 不启用功能（忽略大小写） |
| 忽略全屏 | IgnoreFullScreen | 全屏程序暂停功能 |
| 高质量截图 | ScreenshotHQ | 保留阴影/半透明/鼠标指针 |
| 贴图 / 画中画 | Screenshot.Stick / PiP | 半透明置顶 |

## 3. MouseGesture 字段
Open, WheelSwitch, StartDistance(10), Timeout(1000ms), RestoreEvent, AddMode,
FailColor(#CAD0D3), DrawColor(#E47542), DrawResult, DrawTrace, TraceWidth(3),
TraceArrow, Sensitive(0-100 默认50), FontSize, Offset

## 4. 动作列表（首个元素为动作名，全忽略大小写）
- **Window**: Maximize/Minimize/Top/Center/Close/CloseSimilar/HideTray/ShowTray/ToggleTray
- **Internal**: Exit/Pause/Icon/ClipboardMenu/Exclude/Reload/Config/Settings/Delay/Print/ShowTips/tempstr
- **SendKeys**("Ctrl+C","NOACTIVATE") / SendKeyDown / SendKeyUp / Activate
- **SendClick**(left/right/middle/x1/x2) / MouseMove / SetClipboard
- **Execute** / **Execute2**：变量 `%appdir% %clipboard% %tempstr% %filepath% %filename% %pid% %port%` + 环境变量；参数 hide/admin/wait
- **Screenshot** / **Snapshot**: ToClipboard/ToFile/Stick/PiP/OCR
- **GetClipboard**: ToFile/Stick/OCR；**ScreenshotHQ**: ToClipboard/ToFile + DrawCursor/TransparencyGrid
- **Algorithm**: b64decode/b64encode/urlencode/urldecode/md5/sha1/sha256/qrcode/CyberChef
- **Explorer**: select/recyclebin/turnoffmonitor/ToggleDesktopIcons
- **SetBrightness**: UP/DOWN/DEFAULT；**PostMessage**(msg,wparam,lparam)；**RegSet**(path,name,value)

## 5. 默认行为基线
- 手势 UP→Ctrl+C，DOWN→Ctrl+V，LEFT/RIGHT→前进/后退
- WheelSwitchUp/Down→Ctrl+PageUp/PageDown
- 全局热键 Ctrl+PrtSc→ScreenshotHQ ToFile DrawCursor|TransparencyGrid
- 四角：左上切桌面、左下开始菜单、右下显示桌面
- 忽略全屏默认开、手势默认开、边缘滚动默认开、触发角默认关

## 6. 阶段 1 范围
配置解析/兼容、鼠标钩子、轨迹绘制、手势识别、动作分发框架、SendKeys/Execute/Window/Clipboard/Algorithm 子集、设置界面全部页面（复杂列表页先提供 JSON 编辑）。
