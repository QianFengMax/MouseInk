# MouseInc 逆向规格 · main.cpp（主程序）

> 来源：sos19941015/REA-MouseInc.exe src/main.cpp（1061 行）逆向源码。
> 本文件是本项目 1:1 复刻的权威依据。

## 1. 启动流程
1. CreateMutexW(nullptr,TRUE,L"MouseInc_SingleInstance_Mutex")，已存在则退出
2. CoInitializeEx(COINIT_APARTMENTTHREADED) + GdiplusStartup
3. cfg.load()
4. 注册窗口类 L"MouseIncMainHiddenWnd"（MainWndProc，图标 IDI_MAIN_ICON）
5. RegisterWindowMessageW(L"TaskbarCreated")
6. CreateWindowExW(..., L"MouseInc", WS_OVERLAPPEDWINDOW, 0,0,0,0) → main_hwnd（隐藏，0 尺寸）
7. osd.init(hInstance)
8. 填 rt 回调：on_reload_config / on_open_settings / on_show_clipboard_menu / on_toggle_tray_icon
9. update_tray_icon()
10. register_configured_hotkeys()
11. settings_srv.start(&cfg, main_hwnd, WM_RELOAD_CFG)；rt.settings_port = get_port()
12. osd.update_capslock_led(VK_CAPITAL, cfg.caps_lock_led)
13. query_and_show_ime_indicator(true)；SetTimer(TIMER_CHECK_IME, 100)
14. SetWindowsHookExW(WH_MOUSE_LL, ...)；SetWindowsHookExW(WH_KEYBOARD_LL, ...)
15. 消息循环
16. 退出：Unhook 两个钩子 → brightness.restore_default() → 显形所有 hidden_tray_windows → GdiplusShutdown → CoUninitialize → CloseHandle(mutex)

无命令行参数处理。

## 2. 鼠标钩子（LowLevelMouseProc）
入口：HC_ACTION；g_app.injecting_rbutton || (ms->flags & LLMHF_INJECTED) → 放行。

### 左键 / AutoClip / QuickJump
- WM_LBUTTONDOWN: lbutton_down=true；记 start_pt、down_tick；!paused && cfg.quick_jump → GetAncestor(WindowFromPoint(pt),GA_ROOT) → try_quick_jump_dialog(root)
- WM_LBUTTONUP: was_down=lbutton_down；lbutton_down=false；!paused && cfg.auto_clip && was_down && !fast_paste_triggered：
  dist=hypot(位移)；若 dist>25 && 耗时>120ms → 队列 {"SendKeys","Ctrl+C","NOACTIVATE"} 目标=前台
  最后 fast_paste_triggered=false

### FastPaste
- 条件 !paused && cfg.fast_paste && lbutton_down
- WM_RBUTTONDOWN: hUnder=root；!bypass → fast_paste_triggered=true，队列 {"SendKeys","Ctrl+V","NOACTIVATE"} → hUnder，return 1
- WM_RBUTTONUP && triggered → 复位，return 1

### AltDrag / WheelAltControl
- alt_held = GetAsyncKeyState(VK_MENU)&0x8000
- !paused && alt_held：
  - WM_MBUTTONDOWN && (alt_drag||wheel_alt_control)：hTarget=root；非 bypass → alt_mbutton_down=true, dragged=false, alt_drag_hwnd=hTarget, start_pt, GetWindowRect→start_rc，return 1
  - WM_MOUSEWHEEL && wheel_alt_control：delta=HIWORD(mouseData) → 队列 VolumeUp/VolumeDown 到前台，return 1
- alt_mbutton_down 期间：
  - WM_MOUSEMOVE: dx,dy；未拖动且 hypot>=4 → dragged=true；已拖动 && alt_drag && hwnd && !IsZoomed → SetWindowPos(hwnd, start_rc.left+dx, top+dy, 0,0, NOSIZE|NOZORDER|NOACTIVATE)
  - WM_MBUTTONUP: 未拖动 && wheel_alt_control → 队列 VolumeMute；复位，return 1

### MouseGesture 状态机（!paused && cfg.mouse_gesture.open）
- WM_RBUTTONDOWN: hUnder=root；非 bypass → rbutton_down=true, gesture_active=false, wheel_switched=false, down_tick=last_move_tick=now, start_pt=pt, gesture_target_hwnd=hUnder, gesture_target_exe=get_window_exe_name(hUnder), gesture_points={pt}, osd.reset_gesture_color(cfg)，return 1（吞掉初始右键）
- WM_MOUSEMOVE && rbutton_down: dist=hypot(距 start)；未激活且 dist>=start_distance → gesture_active=true；激活后 last_move_tick=now；点集空或距末点>=3.0 → push；!trace_render_pending → trace_render_pending=true + PostMessage(WM_RENDER_TRACE)
- WM_MOUSEWHEEL && rbutton_down && wheel_switch: delta；sign=WheelSwitchUp/Down；match_rule(sign,target_exe)；命中 → wheel_switched=true，队列该规则 actions → target，return 1
- WM_RBUTTONUP && rbutton_down: rbutton_down=false, trace_render_pending=false, osd.hide_gesture_trace()
  - wheel_switched → 复位 return 1
  - gesture_active：置 false；idle_ms=now-last_move_tick；timeout<=0 || idle_ms<=timeout → record_gesture_geometry；add_mode → 存 last_gesture_points + PostMessage(WM_SHOW_ADD_GESTURE)；否则 recognize(points) → match_rule(sign,target_exe) → 命中队列 actions；return 1
  - 未激活（点击）: injecting_rbutton=true；SendInput RIGHTDOWN+RIGHTUP；injecting_rbutton=false；return 1

### WheelEdge（!paused && wheel_edge_open && (WM_MOUSEWHEEL||WM_MBUTTONDOWN)）
- edge=detect_screen_edge(pt) → side；side->valid → hUnder=root
- 滚轮：delta>0 → up_actions 否则 down_actions，非空 → 队列 → hUnder，return 1
- 中键：press_actions 非空 → 队列，return 1

### HotCorner（!paused && hot_corner_open && WM_MOUSEMOVE）
- c=detect_screen_corner；c!=active_corner → 更新；对应 hc.valid && !actions.empty() → 队列 → 前台

### WheelThrough / WheelNatural（!paused && WM_MOUSEWHEEL && !rbutton_down）
- delta=HIWORD；wheel_natural → delta=-delta
- wheel_through：hUnder=WindowFromPoint(pt)；hUnder && !=前台 → 组 MK_CONTROL/MK_SHIFT → PostMessage(hUnder, WM_MOUSEWHEEL, MAKEWPARAM(keys,delta), MAKELPARAM(pt))，return 1
- 否则若 wheel_natural → 同样 PostMessage，return 1

末尾 CallNextHookEx。轨迹绘制不在钩子内，由 WM_RENDER_TRACE → osd.render_gesture_trace。

## 3. 键盘钩子（LowLevelKeyboardProc）
HC_ACTION 且 !(flags&LLKHF_INJECTED) && !paused。

WM_KEYDOWN/WM_SYSKEYDOWN：
1. KeySound: cfg.key_sound → play_key_sound(key_sound_index)
2. 双击 Ctrl+C: vkCode=='C' && Ctrl && clipboard_manager_open：now-last_ctrl_c_tick<=450 → last=0 + PostMessage(WM_SHOW_CLIPMENU)；否则记 last_ctrl_c_tick=now
3. Keycast: keycast.open → 取 ctrl/alt/shift/win；跳过修饰键本身（VK_CONTROL/LCONTROL/RCONTROL/MENU/LMENU/RMENU/SHIFT/LSHIFT/RSHIFT/LWIN/RWIN）；has_mod；!ignore_single || has_mod → GetKeyNameTextW(scanCode<<16 [|1<<24 if EXTENDED])，拼 "Ctrl + Alt + Shift + Win + "+name，osd.show_banner(chord, cfg, max(1,fade)*400, true)
4. CapsLock: vkCode==VK_CAPITAL → PostMessage(WM_UPDATE_CAPSLOCK)；否则 ESC && caps_unlock && CapsLock 亮 → SendInput CAPITAL down+up（关灯）+ PostMessage(WM_UPDATE_CAPSLOCK)

WM_KEYUP：vkCode==VK_CAPITAL → PostMessage(WM_UPDATE_CAPSLOCK)

## 4. 主窗口消息（MainWndProc）
首行：msg==msg_taskbar_created → tray_added=false; update_tray_icon(); return 0

- WM_TRAYICON: lParam==WM_RBUTTONUP → show_tray_context_menu()；WM_LBUTTONDBLCLK → hidden_tray_windows 非空则逐个 ShowWindow(SW_SHOW)+SetForegroundWindow 并清空，否则 open_settings_ui()
- WM_COMMAND:
  - ID_TRAY_PAUSE(1001): 翻转 paused + update_tray_icon
  - ID_TRAY_SETTINGS(1002): open_settings_ui
  - ID_TRAY_RELOAD(1003): cfg.load → register_configured_hotkeys → update_tray_icon → update_capslock_led → query_and_show_ime_indicator(true) → SetTimer(TIMER_CHECK_IME,100) → show_banner(ReloadSucess,2500,false)
  - ID_TRAY_AUTORUN(1004): toggle_autorun
  - ID_TRAY_MANUAL(1005): ShellExecute https://docs.shuax.com/MouseInc/
  - ID_TRAY_UPDATE(1006): MessageBox 已是最新 2.13.4
  - ID_TRAY_ABOUT(1007): MessageBox About（{0}→2.13.4）
  - ID_TRAY_EXIT(1008): PostQuitMessage(0)
- WM_RENDER_TRACE: trace_render_pending=false；!rbutton_down||!gesture_active → return；idle_ms 超时 → 渲染 NoMatch；否则 recognize → match_rule；标签：add_mode→AddMode(matched)，命中且有 name→rule->name(matched)，sign 非空→NoAction，否则 NoMatch；osd.render_gesture_trace(points,label,matched,cfg)
- WM_UPDATE_CAPSLOCK: query_and_show_ime_indicator(false)
- WM_TIMER: TIMER_CAPS_UNLOCK(9101) → KillTimer；caps_unlock && CapsLock 亮 → SendInput 关 CAPITAL + PostMessage(WM_UPDATE_CAPSLOCK)；TIMER_CHECK_IME(9102) → query_and_show_ime_indicator(false)
- WM_HOTKEY: idx=wParam-4000；!paused && 0<=idx<hotkeys.size() → execute_action_list(hotkeys[idx].actions, 前台)；否则若首动作是 internal pause → 翻转 paused+update_tray_icon
- WM_RELOAD_CFG: 同 ID_TRAY_RELOAD
- WM_EXEC_DEFERRED: 取 pending_actions/target 执行
- WM_SHOW_CLIPMENU: show_clipboard_popup_menu()
- WM_SHOW_ADD_GESTURE: show_new_gesture_dialog(last_gesture_points,cfg) 成功 → show_banner(AddGestureSuccess,2200,false)
- WM_CHECK_IME_STATUS: query_and_show_ime_indicator(false)
- WM_DESTROY: 删托盘 → PostQuitMessage(0)

## 5. 关键函数
- query_and_show_ime_indicator(silent_init): paused return；CapsLock 变化 → update_capslock_led(...,true)，caps_on && caps_unlock → SetTimer(TIMER_CAPS_UNLOCK,30000)，!caps_on → KillTimer；cfg.show_ime → ImmGetDefaultIMEWnd(前台) + SendMessageTimeoutW(WM_IME_CONTROL, IMC_GETCONVERSIONMODE, 60ms)，is_zh=convMode&1，变化 → osd.show_cursor_ime_tip("中"/"英")
- find_top_explorer_folder_path(): EnumWindows 找可见 CabinetWClass/ExploreWClass → EnumChildWindows 找 ToolbarWindow32 → 取文本 ": " 后子串 → PathIsDirectory 验证
- try_quick_jump_dialog(hDlg): quick_jump && hDlg!=last_quickjump_dlg；类名 #32770；含 DUIViewWndClassName 或 SHELLDLL_DefView；取文件夹路径；定位编辑框（GetDlgItem(1148) 或 ComboBoxEx32→ComboBox→Edit）；保存原文→写入路径→WM_COMMAND IDOK→恢复原文；记 last_quickjump_dlg
- is_window_fullscreen(hwnd): GA_ROOT；类名 Progman/WorkerW → false；GetWindowRect vs MonitorFromWindow(MONITOR_DEFAULTTONEAREST).rcMonitor 四边全覆
- should_bypass_target(hwnd): paused || cfg.is_excluded(exe) || (ignore_full_screen && is_window_fullscreen)
- is_autorun_enabled(): HKCU...Run 下 MouseInc 值存在且非空
- toggle_autorun(): 已启用 → RegDeleteValueW；否则 GetModuleFileNameW → PathQuoteSpacesW → RegSetValueExW(REG_SZ)
- update_tray_icon(): NOTIFYICONDATAW(uID=1, NIF_ICON|NIF_MESSAGE|NIF_TIP, 回调 WM_TRAYICON)；LoadImageW(IDI_MAIN_ICON,SM_CXSMICON)→回退 LoadIcon→IDI_APPLICATION；szTip=paused?"MouseInc (Paused)":"MouseInc"；show_tray_icon → NIM_ADD/MODIFY，否则 NIM_DELETE
- register_configured_hotkeys(): UnregisterHotKey(4000..4127) 全清；hotkeys(≤128) 解析 keys（+ 拆分，ctrl/control/alt/shift/win→修饰），MOD_NOREPEAT，RegisterHotKey(main_hwnd, 4000+i, mods, vk)
- queue_deferred_actions(actions,target): 非空 → 存 + PostMessage(WM_EXEC_DEFERRED)
- record_gesture_geometry(pts): gesture_start_pt=front, end_pt=back，包围盒 → last_gesture_rect
- detect_screen_edge(pt): x<=2→左侧；x>=sw-3→右侧；y<=2→上；y>=sh-3→下；否则 -1
- detect_screen_corner(pt): 四角（同上边界组合），否则 -1
- show_clipboard_popup_menu(): clipboard_menu 空 → return；遍历：actions 空且 name 空 → flush + MF_SEPARATOR；actions 空且 name 非空 → 打包 MF_POPUP 子菜单；有 actions → 挂起；尾部 flush；TrackPopupMenu(TPM_RETURNCMD|TPM_NONOTIFY|TPM_RIGHTBUTTON)；ID_CLIP_BASE(2000)+idx → execute_action_list
- show_tray_context_menu(): Help 子菜单(Manual/CheckUpdate/About)；主菜单 Autorun(MF_CHECKED) → 分隔 → Settings/ReloadConfig/Pause(MF_CHECKED) → 分隔 → Help → Exit

## 6. 常量
消息：WM_TRAYICON 101、WM_RELOAD_CFG 102、WM_EXEC_DEFERRED 103、WM_SHOW_CLIPMENU 104、WM_SHOW_ADD_GESTURE 105、WM_CHECK_IME_STATUS 106、WM_RENDER_TRACE 107、WM_UPDATE_CAPSLOCK 108（均为 WM_APP+）
定时器：TIMER_CAPS_UNLOCK 9101(30s)、TIMER_CHECK_IME 9102(100ms)
托盘：ID_TRAY_PAUSE 1001 / SETTINGS 1002 / RELOAD 1003 / AUTORUN 1004 / MANUAL 1005 / UPDATE 1006 / ABOUT 1007 / EXIT 1008；ID_CLIP_BASE 2000；热键基址 4000
线程模型：单 UI 线程；低层钩子回调在主线程；耗时操作全部 PostMessage 到 main_hwnd；钩子内只做状态更新与队列（零阻塞）
