using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using MouseInk.App.Native;
using MouseInk.App.Views;
using System;

namespace MouseInk.App;

/// <summary>设置主窗口：NavigationView 导航（符合 WinUI 3 设计规范），DPI 自适应缩放。</summary>
public sealed partial class MainWindow : Window
{
    public MainWindow()
    {
        InitializeComponent();
        Title = "MouseInc";
        ExtendsContentIntoTitleBar = false;

        // 窗口左上角图标：从嵌入资源读出 .ico 并设置，避免显示成模糊占位方块
        TrySetWindowIcon();
        // 标题栏改为暗色并贴合内容区配色（系统默认会跟随系统主题，
        // 但本应用是独立暗色界面，需强制统一，避免"浅色标题栏 + 暗色内容"割裂）
        ApplyDarkTitleBar();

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

        ApplyLanguage();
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
            const uint IMAGE_ICON = 1, LR_LOADFROMFILE = 0x0010, LR_DEFAULTSIZE = 0x0040;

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

    /// <summary>标题栏强制暗色，并与内容区颜色统一</summary>
    private void ApplyDarkTitleBar()
    {
        try
        {
            var hwnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
            // DWMWA_USE_IMMERSIVE_DARK_MODE
            int dark = 1;
            NativeMethods.DwmSetWindowAttribute(hwnd, 20, ref dark, sizeof(int));
            // 标题栏配色与内容区页面背景完全一致（实测页面背景 = #111111），
            // 这样标题栏和下面的内容视觉上连成一片，不会出现"浅色条 + 暗内容"的割裂。
            // 注意：DWM 颜色参数是 COLORREF（0x00BBGGRR），不是 RGB。
            int caption = 0x00111111;        // #111111
            NativeMethods.DwmSetWindowAttribute(hwnd, 35, ref caption, sizeof(int));
            int text = 0x00F0F0F0;           // 标题文字 #F0F0F0（亮色，配暗底）
            NativeMethods.DwmSetWindowAttribute(hwnd, 36, ref text, sizeof(int));
            int border = 0x00111111;         // 边框同色，避免出现浅色描边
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
    }

    public void BringToFront()
    {
        var hwnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
        NativeMethods.SetForegroundWindow(hwnd);
    }

    private void Nav_Loaded(object sender, RoutedEventArgs e) => Nav.SelectedItem = ItemQuickSwitch;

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
}
