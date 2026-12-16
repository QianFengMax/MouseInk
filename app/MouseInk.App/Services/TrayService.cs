using H.NotifyIcon;
using H.NotifyIcon.Events;
using Microsoft.UI.Dispatching;
using System;
using System.Drawing;

namespace MouseInk.App.Services;

/// <summary>系统托盘图标与右键菜单。</summary>
public sealed class TrayService
{
    private TaskbarIcon? _icon;
    private bool _shown = true;

    public void Create()
    {
        _icon = new TaskbarIcon();
        _icon.ToolTipText = "MouseInk - 鼠标手势增强";
        _icon.NoLeftClickDelay = true;
        try
        {
            using var stream = typeof(TrayService).Assembly.GetManifestResourceStream("MouseInk.App.Assets.AppIcon.ico");
            if (stream is not null) _icon.Icon = new Icon(stream);
        }
        catch { }
        _icon.LeftClick += (_, _) => App.MainWindow?.DispatcherQueue.TryEnqueue(() => App.OpenSettings());
        _icon.DoubleClick += (_, _) => App.MainWindow?.DispatcherQueue.TryEnqueue(() => App.OpenSettings());
        BuildMenu();
    }

    private void BuildMenu()
    {
        var menu = new ContextMenu();
        AddItem(menu, "设置(&S)...", () => App.OpenSettings());
        AddItem(menu, "暂停/恢复", () => Native.CoreApi.SetPause(!Native.CoreApi.IsPaused));
        AddItem(menu, "重新加载配置", () => App.Config.Load());
        AddItem(menu, "开机启动(&A)", ToggleAutostart);
        AddItem(menu, "退出(&X)", () => Environment.Exit(0));
        _icon!.ContextMenu = menu;
    }

    private static void AddItem(ContextMenu menu, string header, Action onClick)
    {
        var item = new MenuItem { Header = header };
        item.Click += (_, _) => onClick();
        menu.Items.Add(item);
    }

    private void ToggleAutostart()
    {
        try
        {
            using var key = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(
                @"Software\Microsoft\Windows\CurrentVersion\Run", true);
            if (key is null) return;
            var exe = Environment.ProcessPath ?? "";
            if (key.GetValue("MouseInk") is null)
                key.SetValue("MouseInk", $"\"{exe}\"");
            else
                key.DeleteValue("MouseInk", false);
        }
        catch { }
    }

    public void ToggleIcon()
    {
        _shown = !_shown;
        if (_shown) _icon?.Show(); else _icon?.Hide();
    }

    public void ShowNotice(string title, string message)
    {
        try { _icon?.ShowNotification(title, message); } catch { }
    }
}
