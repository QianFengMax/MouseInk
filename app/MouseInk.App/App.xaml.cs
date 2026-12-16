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
        var log = System.IO.Path.Combine(AppContext.BaseDirectory, "startup.log");
        void L(string m) { try { System.IO.File.AppendAllText(log, DateTime.Now.ToString("HH:mm:ss.fff") + " " + m + "\r\n"); } catch { } }
        L("main enter");
        try
        {
            var selfContained = System.IO.File.Exists(
                System.IO.Path.Combine(AppContext.BaseDirectory, "Microsoft.WindowsAppRuntime.dll"));
            L("selfContained=" + selfContained);
            // self-contained 已内含 WinAppSDK，再调用 Bootstrap 会与包内 DLL 冲突导致 native 崩溃
            if (!selfContained)
            {
                L("bootstrap begin");
                Microsoft.Windows.ApplicationModel.DynamicDependency.Bootstrap.Initialize(0x00020007);
                L("bootstrap ok");
            }
        }
        catch (Exception ex) { L("bootstrap FAILED: " + ex); }
        try
        {
            WinRT.ComWrappersSupport.InitializeComWrappers();
            L("comwrappers ok");
            Application.Start(_ =>
            {
                L("app start callback");
                var ctx = new Microsoft.UI.Dispatching.DispatcherQueueSynchronizationContext(
                    Microsoft.UI.Dispatching.DispatcherQueue.GetForCurrentThread());
                SynchronizationContext.SetSynchronizationContext(ctx);
                L("ctx ok");
                try { new App(); L("app created"); } catch (Exception ex) { L("app ctor FAILED: " + ex); }
            });
            L("app start returned");
        }
        catch (Exception ex) { L("start FAILED: " + ex); }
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
