using H.NotifyIcon;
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
        // H.NotifyIcon 2.x 在不同目标上的菜单类型不一致；阶段 1 用通知+双击进入设置，
        // 暂停/退出/开机启动等通过托盘通知与设置界面提供，避免 API 版本耦合。
        _icon!.ContextMenu = null;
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
