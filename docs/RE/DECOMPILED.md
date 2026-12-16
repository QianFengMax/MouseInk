# MouseInc v2.13.4 反编译规格（Ghidra 全量）

> 来源：GitHub Actions x64 runner 上 Ghidra 12.2 对 `MouseInc.exe` v2.13.4 (x86, SHA256 `2007971f...`) 的完整反编译。
> 产物：4,070 函数 / 3,996 成功反编译 / 0 失败 / 153,740 行 C 伪代码。
> 临时反编译仓库已按使用后删除。

## 1. PE 嵌入资源（权威清单）

| 类型 | 名称 | 大小 | SHA256（前缀） |
|---|---|---|---|
| JSON | DEFAULT | **19,536** | `b5f9867c5fd9...` |
| PNG | SHADOW | 1,454 | `2ddcdb9323c8...` |
| WAVE | KEY0 | 50,732 | `14f96f706ea3...` |
| WAVE | KEY1 | 18,476 | `ec8258588f2d...` |
| WAVE | KEY2 | 18,476 | `ded780cc0191...` |
| WAVE | KEY3 | 16,172 | `d2f72e3e4386...` |
| WAVE | KEY4 | 13,868 | `69596c166851...` |
| WAVE | VOLUME0 | 20,780 | `4228ad8521fa...` |
| WAVE | VOLUME1 | 13,868 | `8308fb75f199...` |
| RT_ICON | 1 (16×16) | 1,128 | `200ae0923dd8...` |
| RT_ICON | 2 (48×48) | 9,640 | `e667d814f778...` |
| RT_ICON | 3 (256×256) | 9,386 | `27fa18c64f7b...` |
| RT_ICON | 4 (32×32) | 4,264 | `0b2f62303a60...` |
| RT_GROUP_ICON | ICON | 62 | `5e860dab6d6e...` |
| RT_MANIFEST | 1 | 1,194 | `21b8289d5d6e...` |
| RT_VERSION | 1 | 668 | `0b983bc4a5f8...` |

## 2. 导入表（17 DLL / 468 函数）

关键依赖：`gdiplus.dll(62)` `KERNEL32(113)` `USER32(104)` `GDI32(15)` `COMDLG32(1)`
`ADVAPI32(10)` `SHELL32(13)` `ole32(9)` `OLEAUT32(4)` `dwmapi(3)` `WINMM(2)` `IMM32(1)`
`SHLWAPI(11)` `VERSION(3)` `WS2_32(18)` `WININET(12)` `msvcrt(87)`

**无导出**（纯 EXE）。

## 3. 动作分发器（FUN_0045f553）

按序 if-else 比较（大小写归一化后）：
`window` → `postmessage` → `internal` → `sendkeys` → `sendkeydown` → `sendkeyup` → `activate`
→ `sendclick` → `mousemove` → `setclipboard` → `execute` → `execute2` → `screenshot`
→ `snapshot` → `getclipboard` → `screenshothq` → `algorithm` → `explorer`
→ `setbrightness` → `regset` → 未知则静默。

## 4. SetBrightness 真实逻辑（FUN_0045edca）

```c
if (参数个数 < 2) return;
if ("up")   delta = +5;
else if ("down") delta = -5;
else { g_brightness = 100; goto done; }     // DEFAULT 及任何其它值
g_brightness = clamp(g_brightness + delta, 0, 100);
```
即 **每步 5%（不是我原先写的 10%）**。

## 5. WheelSwitch 判定（FUN_0044c70c）

```c
if (!MouseGesture.Open) return;
if (!GetConfigBool("MouseGesture","WheelSwitch",true)) return;
状态.wheel_switched = 1;
hTarget = WindowFromPoint(pt); exe = GetExeName(hTarget);
sign = (mouseData 的 bit15 == 0) ? "WheelSwitchUp" : "WheelSwitchDown";
rule = MatchRule(sign, exe);
if (rule) { 目标=WindowFromPoint; 执行 rule.Actions; }
```
**注意**：判定用 mouseData bit15（滚轮方向符号位），不是 delta 数值。

## 6. 配置读取的默认值（代码内 fallback，配置文件优先）

| 键 | 代码默认值 |
|---|---|
| MouseGesture.Open | true |
| MouseGesture.WheelSwitch | true |
| MouseGesture.StartDistance | **10** |
| MouseGesture.Timeout | **1000** |
| MouseGesture.Sensitive | **0x32 = 50** |
| MouseGesture.TraceWidth | **3**（最小 5） |
| MouseGesture.Offset | **0x96 = 150** |
| MouseGesture.DrawTrace / DrawResult / TraceArrow / RandColor / RestoreEvent / AddMode | 各自布尔 |
| WheelEdge.Open | true |
| HotCorner.Open | 布尔 |
| ClipboardManager.Open | 布尔 |
| Keycast.Open / Keycast.IgnoreSingle | 布尔 |
| Keycast.FontSize | **0x18 = 24** |

（另 12 个配置读取点已全部核对，无遗漏）

## 7. 设置界面架构（重要）

**原版用本地 HTTP 服务器 + 浏览器**，不用原生窗口：

- 内嵌资源 `/MouseInc.Settings.zip`（即 SETTINGS.html 前端，1.26MB）
- HTTP 服务器：mongoose（`src/Web/mongoose.c` 出现在字符串表）
- 端口通过 `DAT_004fadb4` 保存，格式 `[MouseInc][%d]%s` 记日志
- 打开设置行为（FUN_0045b065）：
  ```c
  if (GetAsyncKeyState(VK_SHIFT) < 0)
      url = "http://localhost:8080?port=%d";      // 按住 Shift = 本地调试
  else
      url = "https://tools.shuax.com/mouseinc/?port=%d";  // 正常 = 在线托管
  ShellExecute → 默认浏览器
  ```

**本重写改为原生 WinUI3 窗口**，不实现 HTTP 服务器；`%port%` 变量固定为 0。

## 8. 其它确证的字符串常量的

- `https://update.shuax.com/MouseInc/update.json`（检查更新）
- `https://docs.shuax.com/MouseInc/`（使用手册）
- `https://shuax.com/project/mouseinc/`（项目主页）
- `https://gchq.github.io/CyberChef/#input=`（Algorithm cyberchef）
- `http://aidemo.youdao.com/ocrapi1`（OCR，v2.13.4 用有道在线接口，无 oneocr/WinRT OCR）
- 用户代理 `MouseInc/2.13.4`
- 调试日志格式 `[MouseInc][%d]%s\n`
- 窗口类名：`MouseInc`、`PipWindow`

## 9. 配置结构

官方 DEFAULT.json 30 个顶层键，与 REA 逆向版**完全一致**（36 手势模板 / 22 通用手势 / 12 热键 / 27 剪贴板菜单 / 三语言 Locales）。
字段名与默认值见 `crates/mouseink-core/res/DEFAULT.json`（已用官方版覆盖）。

## 10. 残差未知

- 反编译器无法恢复 C++ 类名/虚表语义（伪代码中为 FUN_xxxx / this+offset）
- DWM 缩略图、分层窗口绘制细节需对照 UI 行为验证
- OCR 网络请求体格式未逐一还原（仅确认端点）
- 已删除的临时仓库不可再取（本地产物保留于 `_ref/analysis/`）
