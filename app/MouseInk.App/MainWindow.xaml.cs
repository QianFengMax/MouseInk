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
        try
        {
            ContentFrame.Content = tag switch
            {
                "General" => new GeneralPage(),
                "Gesture" => new GesturePage(),
                "Keycast" => new KeycastPage(),
                "Exclude" => new ExcludePage(),
                "About" => new AboutPage(),
                _ => new GeneralPage()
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
}
