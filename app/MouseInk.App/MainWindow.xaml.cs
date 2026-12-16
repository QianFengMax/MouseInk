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

        // 按显示器 DPI 缩放窗口逻辑尺寸（96 DPI 基准），保证高缩放比下布局完整
        var hwnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
        var dpi = NativeMethods.GetDpiForWindow(hwnd);
        double scale = dpi > 0 ? dpi / 96.0 : 1.0;
        AppWindow.Resize(new Windows.Graphics.SizeInt32((int)(960 * scale), (int)(640 * scale)));

        ApplyLanguage();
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
}
