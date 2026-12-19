using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Composition.SystemBackdrops;
using MouseInk.App.Localization;
using MouseInk.App.Native;
using MouseInk.App.Views;
using System;
using System.Collections.Generic;

namespace MouseInk.App;

/// <summary>设置主窗口：NavigationView 导航（符合 WinUI 3 设计规范），DPI 自适应缩放。</summary>
public sealed partial class MainWindow : Window
{
    public MainWindow()
    {
        InitializeComponent();
        Title = "MouseInc";

        // 标题栏处理：模仿 Windows 11「设置」应用
        //  ExtendsContentIntoTitleBar = true 让内容（含左侧导航条）一直延伸到窗口顶部，
        //  再用 SetTitleBar 指定可拖拽区域，这样标题栏与内容同色、没有割裂感。
        ExtendsContentIntoTitleBar = true;
        SetTitleBar(AppTitleBar);

        // 窗口左上角图标：从嵌入资源读出 .ico 并设置，避免显示成模糊占位方块
        TrySetWindowIcon();
        // 暗色标题栏 + Mica 背景材质（系统不支持时自动回退为纯色）
        ApplyDarkTitleBar();
        TryEnableMica();

        // WinUI3 的 AppWindow.Resize 以物理像素为单位，系统已按 DPI 缩放布局。
        // 这里只设一个基础像素尺寸，避免二次缩放导致高 DPI 下窗口过大。
        var hwnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
        var dpi = NativeMethods.GetDpiForWindow(hwnd);
        double dpiScale = dpi > 0 ? dpi / 96.0 : 1.0;
        // 目标逻辑尺寸 960x640 DIP → 物理像素 = DIP * dpiScale（WinUI 自动处理，此处设像素上限）
        AppWindow.Resize(new Windows.Graphics.SizeInt32((int)(960 * dpiScale), (int)(640 * dpiScale)));

        // 允许自由缩放，并设最小尺寸（防止布局挤压）
        if (AppWindow.Presenter is OverlappedPresenter op)
        {
            op.IsResizable = true;
            op.IsMaximizable = true;
            op.IsMinimizable = true;
        }

        // 最小窗口尺寸限制：拦截 WM_GETMINMAXINFO，避免窗口缩得过小导致标题栏/内容重叠
        NativeMethods.EnforceMinSize(hwnd, (uint)dpi);
        // 侧栏始终展开（PaneDisplayMode=Left 已固定展开，这里在尺寸/状态变化时再兜底一次）
        EnsurePaneOpen();
        AppWindow.Changed += (_, _) => EnsurePaneOpen();

        // 关闭主窗口 = 退到托盘（隐藏而非销毁）。
        // 隐藏是托盘应用的行业标准做法：窗口隐藏后 DWM 会回收其离屏资源，内存占用很小，
        // 且下次打开秒开并保留上次的位置/状态；而"销毁窗口"会让 WinUI 的 UI 线程退出、
        // 连带把整个进程（含 Rust 钩子和托盘）一起结束，反而破坏常驻。
        AppWindow.Closing += OnAppWindowClosing;

        ApplyLanguage();
    }

    private bool _allowClose;

    /// <summary>
    /// 用户点关闭按钮时：取消这次关闭，改为隐藏到托盘。
    /// 只有程序真正退出（托盘"退出"）时才置 _allowClose=true 放行。
    /// </summary>
    private void OnAppWindowClosing(AppWindow sender, AppWindowClosingEventArgs args)
    {
        if (_allowClose) return;
        args.Cancel = true;
        try { AppWindow.Hide(); } catch { }
    }

    /// <summary>真正关闭窗口（供程序退出时使用）。</summary>
    public void ForceClose()
    {
        _allowClose = true;
        Close();
    }

    /// <summary>
    /// 设置窗口左上角图标。
    /// 直接给 Win32 窗口发 WM_SETICON 是最可靠的方式（WinUI3 的 Window 没有 Icon 属性）。
    /// 优先从 exe 自身资源取（与任务栏/托盘图标一致），否则回退到安装目录的 Assets\AppIcon.ico。
    /// </summary>
    private void TrySetWindowIcon()
    {
        try
        {
            var hwnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
            const int WM_SETICON = 0x0080, ICON_SMALL = 0, ICON_BIG = 1;
            const uint IMAGE_ICON = 1, LR_LOADFROMFILE = 0x0010;

            IntPtr hIcon = IntPtr.Zero;

            // 1) 从 exe 内嵌资源取（ApplicationIcon 编译进 exe，索引 0 即主图标）
            var iconPath = System.IO.Path.Combine(AppContext.BaseDirectory, "Assets", "AppIcon.ico");
            if (System.IO.File.Exists(iconPath))
            {
                var p = System.Runtime.InteropServices.Marshal.StringToHGlobalUni(iconPath);
                try { hIcon = NativeMethods.LoadImageW(IntPtr.Zero, p, IMAGE_ICON, 0, 0, LR_LOADFROMFILE); }
                finally { System.Runtime.InteropServices.Marshal.FreeHGlobal(p); }
            }

            // 2) 回退：窗口类图标 / 系统默认图标
            if (hIcon == IntPtr.Zero)
                hIcon = NativeMethods.GetClassLongPtrW(hwnd, -14 /*GCLP_HICON*/);
            if (hIcon == IntPtr.Zero)
                hIcon = NativeMethods.LoadIconW(IntPtr.Zero, 32512 /*IDI_APPLICATION*/);

            if (hIcon == IntPtr.Zero) return;
            NativeMethods.SendMessageW(hwnd, WM_SETICON, ICON_BIG, hIcon);
            NativeMethods.SendMessageW(hwnd, WM_SETICON, ICON_SMALL, hIcon);
        }
        catch { }
    }

    /// <summary>
    /// 启用 Mica 背景材质（Windows 11 22H2+），与 Windows「设置」应用观感一致。
    /// 用 Window.SystemBackdrop 这个官方入口，最简洁；不支持的系统自动回退纯色。
    /// </summary>
    private void TryEnableMica()
    {
        try
        {
            if (!MicaController.IsSupported()) return;
            SystemBackdrop = new MicaBackdrop { Kind = MicaKind.BaseAlt };
        }
        catch { }
    }

    /// <summary>
    /// 标题栏配色。
    /// 注意：如果 Mica 生效，就不要再设 DWMWA_CAPTION_COLOR —— 那个纯色会盖掉 Mica，
    /// 使标题栏变成一块死板的深灰，反而破坏"内容延伸到标题栏"的效果。
    /// 只有在 Mica 不可用（旧系统/远程桌面）时才用纯色兜底。
    /// </summary>
    private void ApplyDarkTitleBar()
    {
        try
        {
            var hwnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
            // 暗色模式始终开启（系统按钮/文字用亮色）
            int dark = 1;
            NativeMethods.DwmSetWindowAttribute(hwnd, 20, ref dark, sizeof(int));

            // Mica 可用时不涂纯色，交给材质本身表现
            if (MicaController.IsSupported()) return;

            // 兜底：与页面背景 #111111 一致的纯色（COLORREF = 0x00BBGGRR）
            int caption = 0x00111111;
            NativeMethods.DwmSetWindowAttribute(hwnd, 35, ref caption, sizeof(int));
            int text = 0x00F0F0F0;
            NativeMethods.DwmSetWindowAttribute(hwnd, 36, ref text, sizeof(int));
            int border = 0x00111111;
            NativeMethods.DwmSetWindowAttribute(hwnd, 34, ref border, sizeof(int));
        }
        catch { }
    }

    /// <summary>按当前语言刷新导航项文案</summary>
    public void ApplyLanguage()
    {
        ItemQuickSwitch.Content = Strings.T("quick_switch");
        ItemExclude.Content = Strings.T("exclude");
        ItemGesture.Content = Strings.T("mousegesture");
        ItemGestureSettings.Content = Strings.T("gesture_settings");
        ItemGestureList.Content = Strings.T("gesture_list");
        ItemMatchGlobal.Content = Strings.T("match_global");
        ItemMatchCustom.Content = Strings.T("match_custom");
        ItemCustomMatch.Content = Strings.T("custom_match");
        ItemDemo.Content = Strings.T("demo");
        ItemOther.Content = Strings.T("more");
        ItemEdge.Content = Strings.T("edge");
        ItemCorner.Content = Strings.T("corner_page");
        ItemCopyMenu.Content = Strings.T("copy_menu");
        ItemHotkey.Content = Strings.T("hotkey");
        ItemKeycast.Content = Strings.T("keycast_page");
        ItemI18n.Content = Strings.T("i18n");
        ItemVersion.Content = Strings.T("version");
        SearchBox.PlaceholderText = Strings.T("search_placeholder");
    }

    public void BringToFront()
    {
        var hwnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
        NativeMethods.SetForegroundWindow(hwnd);
    }

    /// <summary>确保侧栏处于展开状态（正常/最大化都显示文字标签）。</summary>
    private void EnsurePaneOpen()
    {
        if (!Nav.IsPaneOpen) Nav.IsPaneOpen = true;
    }

    // ---------- 设置搜索 ----------
    private List<SearchCatalog.Entry>? _searchEntries;
    private string _pendingKeyword = "";

    private void SearchBox_TextChanged(AutoSuggestBox sender, AutoSuggestBoxTextChangedEventArgs args)
    {
        if (args.Reason != AutoSuggestionBoxTextChangeReason.UserInput)
        {
            sender.ItemsSource = null;
            return;
        }
        var q = sender.Text.Trim();
        if (q.Length == 0)
        {
            sender.ItemsSource = null;
            return;
        }
        _searchEntries ??= SearchCatalog.Build();
        var lower = q.ToLowerInvariant();
        var results = new List<SearchCatalog.Entry>();
        foreach (var e in _searchEntries)
        {
            if (e.Haystack.Contains(lower)) results.Add(e);
            if (results.Count >= 12) break;
        }
        sender.ItemsSource = results;
    }

    private void SearchBox_QuerySubmitted(AutoSuggestBox sender, AutoSuggestBoxQuerySubmittedEventArgs args)
    {
        var chosen = args.ChosenSuggestion as SearchCatalog.Entry;
        if (chosen == null)
        {
            // 直接回车：取第一条匹配项
            if (sender.Text.Trim().Length > 0 && sender.ItemsSource is IEnumerable<SearchCatalog.Entry> list)
            {
                foreach (var e in list) { chosen = e; break; }
            }
        }
        if (chosen != null) NavigateToSearchResult(chosen);
    }

    private void SearchBox_SuggestionChosen(AutoSuggestBox sender, AutoSuggestBoxSuggestionChosenEventArgs args)
    {
        if (args.SelectedItem is SearchCatalog.Entry e)
        {
            // 预览时把完整路径显示到输入框
            sender.Text = e.Path;
        }
    }

    /// <summary>跳转到搜索目标页，并（若有关键字）把该设置项滚动到可视区并高亮。</summary>
    private void NavigateToSearchResult(SearchCatalog.Entry entry)
    {
        _pendingKeyword = entry.Keyword ?? "";
        NavigateToTag(entry.Tag);
        // 清空搜索框，恢复干净界面
        SearchBox.Text = "";
        SearchBox.ItemsSource = null;
    }

    /// <summary>按 Tag 选中对应导航项，触发页面切换。</summary>
    private void NavigateToTag(string tag)
    {
        // 展开父级分组，确保子项可见可选中
        var item = FindNavItem(tag);
        if (item == null) return;
        ExpandAncestors(item);
        Nav.SelectedItem = item;
    }

    private NavigationViewItem? FindNavItem(string tag)
    {
        foreach (var obj in Nav.MenuItems)
            if (FindIn(obj, tag) is NavigationViewItem found) return found;
        return null;
    }

    private static NavigationViewItem? FindIn(object node, string tag)
    {
        if (node is NavigationViewItem ni)
        {
            if ((ni.Tag?.ToString() ?? "") == tag) return ni;
            foreach (var child in ni.MenuItems)
                if (FindIn(child, tag) is NavigationViewItem f) return f;
        }
        return null;
    }

    /// <summary>展开包含目标项的父分组（NavigationViewItem 的 MenuItems 是只读枚举，反查父级）。</summary>
    private void ExpandAncestors(NavigationViewItem target)
    {
        foreach (var obj in Nav.MenuItems)
        {
            if (obj is NavigationViewItem parent)
            {
                foreach (var child in parent.MenuItems)
                {
                    if (ReferenceEquals(child, target))
                    {
                        parent.IsExpanded = true;
                        return;
                    }
                }
            }
        }
    }

    // ---------- 页内定位高亮 ----------
    /// <summary>页面切换完成后，取走待定位关键字（由页面在 Loaded 时消费）。</summary>
    internal string TakePendingKeyword()
    {
        var k = _pendingKeyword;
        _pendingKeyword = "";
        return k;
    }

    private void Nav_Loaded(object sender, RoutedEventArgs e) { Nav.SelectedItem = ItemQuickSwitch; EnsurePaneOpen(); }

    private void Nav_SelectionChanged(NavigationView sender, NavigationViewSelectionChangedEventArgs args)
    {
        if (args.SelectedItem is not NavigationViewItem item) return;
        var tag = item.Tag?.ToString() ?? "";
        try
        {
            ContentFrame.Content = tag switch
            {
                "QuickSwitch" => new QuickSwitchPage(),
                "Exclude" => new ExcludePage(),
                "GestureSettings" => new GestureSettingsPage(),
                "GestureList" => new GestureListPage(),
                "MatchGlobal" => new MatchGlobalPage(),
                "MatchCustom" => new MatchCustomPage(),
                "CustomMatch" => new CustomMatchPage(),
                "Demo" => new DemoPage(),
                "Edge" => new EdgePage(),
                "Corner" => new CornerPage(),
                "CopyMenu" => new CopyMenuPage(),
                "Hotkey" => new HotkeyPage(),
                "Keycast" => new KeycastPage(),
                "I18n" => new I18nPage(),
                "Version" => new VersionPage(),
                _ => new QuickSwitchPage()
            };
        }
        catch (Exception ex)
        {
            System.IO.File.AppendAllText(System.IO.Path.Combine(AppContext.BaseDirectory, "startup.log"),
                DateTime.Now.ToString("HH:mm:ss.fff") + " nav '" + tag + "' FAILED: " + ex + "\r\n");
        }

        // 搜索跳转：页面构建后按关键字滚动定位并高亮目标设置项
        var kw = TakePendingKeyword();
        if (!string.IsNullOrEmpty(kw))
            DispatcherQueue.TryEnqueue(() => HighlightKeyword(kw));
    }

    /// <summary>在当前内容页里查找文字匹配的第一个 TextBlock，滚动到可视区并短暂高亮。</summary>
    private void HighlightKeyword(string keyword)
    {
        if (ContentFrame.Content is not DependencyObject page) return;
        var target = FindTextBlock(page, keyword);
        if (target == null) return;
        // 滚动到目标（ScrollViewer 自动把它带进视口）
        target.StartBringIntoView(new BringIntoViewOptions { AnimationDesired = true });
        // 短暂高亮：TextBlock 无 Background，用 Foreground 变为主题强调色并闪烁两次提示
        var oldFg = target.Foreground;
        var accent = new SolidColorBrush(global::Windows.UI.Color.FromArgb(255, 255, 140, 0));
        int ticks = 0;
        var timer = DispatcherQueue.CreateTimer();
        timer.Interval = TimeSpan.FromMilliseconds(350);
        timer.IsRepeating = true;
        timer.Tick += (_, _) =>
        {
            ticks++;
            target.Foreground = (ticks % 2 == 1) ? accent : oldFg;
            if (ticks >= 6) { target.Foreground = oldFg; timer.Stop(); }
        };
        target.Foreground = accent;
        ticks = 1;
        timer.Start();
    }

    private static TextBlock? FindTextBlock(DependencyObject root, string keyword)
    {
        int count = VisualTreeHelper.GetChildrenCount(root);
        for (int i = 0; i < count; i++)
        {
            var child = VisualTreeHelper.GetChild(root, i);
            if (child is TextBlock tb && !string.IsNullOrEmpty(tb.Text)
                && tb.Text.Contains(keyword, StringComparison.OrdinalIgnoreCase))
                return tb;
            var deeper = FindTextBlock(child, keyword);
            if (deeper != null) return deeper;
        }
        return null;
    }
}

internal static class NativeMethods
{
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    internal static extern bool SetForegroundWindow(IntPtr hWnd);

    [System.Runtime.InteropServices.DllImport("user32.dll")]
    internal static extern uint GetDpiForWindow(IntPtr hWnd);

    [System.Runtime.InteropServices.DllImport("user32.dll")]
    internal static extern IntPtr SendMessageW(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);

    [System.Runtime.InteropServices.DllImport("dwmapi.dll")]
    internal static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);

    [System.Runtime.InteropServices.DllImport("user32.dll", CharSet = System.Runtime.InteropServices.CharSet.Unicode)]
    internal static extern IntPtr LoadImageW(IntPtr hInst, IntPtr name, uint type, int cx, int cy, uint load);

    [System.Runtime.InteropServices.DllImport("user32.dll")]
    internal static extern IntPtr GetClassLongPtrW(IntPtr hWnd, int nIndex);

    [System.Runtime.InteropServices.DllImport("user32.dll")]
    internal static extern IntPtr LoadIconW(IntPtr hInst, int name);

    // 最小窗口尺寸：子类化窗口过程拦截 WM_GETMINMAXINFO
    [System.Runtime.InteropServices.DllImport("user32.dll", EntryPoint = "SetWindowLongPtrW")]
    internal static extern IntPtr SetWindowLongPtrW(IntPtr hWnd, int nIndex, IntPtr dwNewLong);

    [System.Runtime.InteropServices.DllImport("user32.dll", EntryPoint = "CallWindowProcW")]
    internal static extern IntPtr CallWindowProcW(IntPtr lpPrevWndFunc, IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);

    internal delegate IntPtr SubclassProc(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);

    [System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
    internal struct POINT { public int X, Y; }

    [System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
    internal struct MINMAXINFO
    {
        public POINT ptReserved;
        public POINT ptMaxSize;
        public POINT ptMaxPosition;
        public POINT ptMinTrackSize;
        public POINT ptMaxTrackSize;
    }

    private const int GWLP_WNDPROC = -4;
    private const uint WM_GETMINMAXINFO = 0x0024;
    // 最小逻辑尺寸（DIP），按当前 DPI 换算成物理像素
    private const double MinWidthDip = 760;
    private const double MinHeightDip = 520;
    private static IntPtr _origWndProc = IntPtr.Zero;
    private static SubclassProc? _minSizeProc;
    private static uint _minSizeDpi = 96;

    /// <summary>设置窗口最小尺寸：子类化窗口过程，限制拖拽缩放的最小宽高，防止布局挤压重叠。</summary>
    internal static void EnforceMinSize(IntPtr hwnd, uint dpi)
    {
        _minSizeDpi = dpi > 0 ? dpi : 96;
        _minSizeProc = MinSizeWndProc;
        _origWndProc = SetWindowLongPtrW(hwnd, GWLP_WNDPROC,
            System.Runtime.InteropServices.Marshal.GetFunctionPointerForDelegate(_minSizeProc));
    }

    private static IntPtr MinSizeWndProc(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam)
    {
        if (msg == WM_GETMINMAXINFO && lParam != IntPtr.Zero)
        {
            var mmi = System.Runtime.InteropServices.Marshal.PtrToStructure<MINMAXINFO>(lParam);
            double scale = _minSizeDpi / 96.0;
            mmi.ptMinTrackSize.X = (int)(MinWidthDip * scale);
            mmi.ptMinTrackSize.Y = (int)(MinHeightDip * scale);
            System.Runtime.InteropServices.Marshal.StructureToPtr(mmi, lParam, false);
        }
        return CallWindowProcW(_origWndProc, hWnd, msg, wParam, lParam);
    }
}
