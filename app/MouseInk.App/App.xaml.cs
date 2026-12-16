using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Services;
using System;

namespace MouseInk.App;

public partial class App : Application
{
    public static ConfigService Config { get; } = new();
    public static ActionService Actions { get; } = new();
    public static TrayService? Tray { get; private set; }
    public static Window? MainWindow { get; set; }

    public App()
    {
        InitializeComponent();
        UnhandledException += (_, e) => e.Handled = true;
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        Config.Load();
        Actions.Initialize();
        Tray = new TrayService();
        Tray.Create();
        MainWindow = new MainWindow();
        if (!Config.Current.GetBool("ShowTrayIcon", true))
            MainWindow.Activate();
    }

    public static void OpenSettings()
    {
        if (MainWindow is null) return;
        MainWindow.Activate();
        MainWindow.BringToFront();
    }

    public static void ShowNotice(string title, string message) => Tray?.ShowNotice(title, message);
}
