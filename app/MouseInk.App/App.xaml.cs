using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Services;
using System;
using System.Threading;

namespace MouseInk.App;

public partial class App : Application
{
    [STAThread]
    static void Main()
    {
        // self-contained 包内含 WinAppSDK 运行时；framework-dependent 时引导为必需（否则 XAML 崩溃 0xC000027B）
        try { Microsoft.Windows.ApplicationModel.DynamicDependency.Bootstrap.Initialize(0x00020007); } catch { }
        WinRT.ComWrappersSupport.InitializeComWrappers();
        Application.Start(_ =>
        {
            var ctx = new Microsoft.UI.Dispatching.DispatcherQueueSynchronizationContext(
                Microsoft.UI.Dispatching.DispatcherQueue.GetForCurrentThread());
            SynchronizationContext.SetSynchronizationContext(ctx);
            new App();
        });
    }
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
        if (!Config.GetBool("ShowTrayIcon", true))
            MainWindow.Activate();
    }

    public static void OpenSettings()
    {
        if (MainWindow is null) return;
        MainWindow.Activate();
        (MainWindow as MainWindow)?.BringToFront();
    }

    public static void ShowNotice(string title, string message) => Tray?.ShowNotice(title, message);
}
