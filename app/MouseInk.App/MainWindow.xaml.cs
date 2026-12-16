using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Native;
using MouseInk.App.Views;
using System;

namespace MouseInk.App;

public sealed partial class MainWindow : Window
{
    public MainWindow()
    {
        InitializeComponent();
        VersionText.Text = "核心 " + CoreApi.Version;
        ExtendsContentIntoTitleBar = false;
        // WinUI3 的 Window XAML 不支持 Width/Height/MinWidth/MinHeight，需用 AppWindow
        AppWindow.Resize(new Windows.Graphics.SizeInt32(1060, 720));
    }

    public void BringToFront()
    {
        var hwnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
        NativeMethods.SetForegroundWindow(hwnd);
    }

    private void Nav_Loaded(object sender, RoutedEventArgs e) => Nav.SelectedItem = Nav.MenuItems[0];

    private void Nav_SelectionChanged(NavigationView sender, NavigationViewSelectionChangedEventArgs args)
    {
        if (args.SelectedItem is not NavigationViewItem item) return;
        var tag = item.Tag?.ToString() ?? "";
        ContentFrame.Content = tag switch
        {
            "General" => new GeneralPage(),
            "Gesture" => new GesturePage(),
            "Edge" => new EdgePage(),
            "Corner" => new CornerPage(),
            "Hotkey" => new HotkeyPage(),
            "Copy" => new CopyPage(),
            "Keycast" => new KeycastPage(),
            "List" => new ListPage(),
            "CustomMatch" => new CustomMatchPage(),
            "Exclude" => new ExcludePage(),
            "About" => new AboutPage(),
            _ => new GeneralPage()
        };
    }
}

internal static class NativeMethods
{
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    internal static extern bool SetForegroundWindow(IntPtr hWnd);
}
