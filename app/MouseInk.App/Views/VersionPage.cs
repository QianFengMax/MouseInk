using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using MouseInk.App.Native;

namespace MouseInk.App.Views;

public sealed class VersionPage : Page
{
    public VersionPage()
    {
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("version"), "MouseInk · WinUI 3 + Rust 重写版"));
        var g = UiKit.Stack(8);
        g.Children.Add(new TextBlock { Text = "版本：0.1.0（对标 MouseInc 2.13.4）", FontSize = 14 });
        g.Children.Add(new TextBlock { Text = "核心：" + CoreApi.Version, FontSize = 13, Foreground = UiKit.Secondary });
        g.Children.Add(new TextBlock { Text = "界面：WinUI 3 (Windows App SDK 2.7.2) / .NET 11", FontSize = 13, Foreground = UiKit.Secondary });
        g.Children.Add(new TextBlock { Text = "项目：https://github.com/QianFengMax/MouseInk", FontSize = 13, Foreground = UiKit.Secondary });
        root.Children.Add(UiKit.Card(g));
        Content = UiKit.Scroll(root);
    }
}
