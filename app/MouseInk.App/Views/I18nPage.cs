using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

public sealed class I18nPage : Page
{
    public I18nPage()
    {
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("i18n"), "界面语言（跟随系统 / 简体中文 / 繁體中文 / English）"));
        var cur = App.Config.GetString("Language", "auto");
        var idx = cur switch { "zh-CN" => 1, "zh-TW" => 2, "en-US" => 3, _ => 0 };
        var g = UiKit.Stack();
        g.Children.Add(UiKit.SelectRow("语言", new[] { "跟随系统", "简体中文", "繁體中文", "English" }, idx, i =>
        {
            var v = i switch { 1 => "zh-CN", 2 => "zh-TW", 3 => "en-US", _ => "auto" };
            App.Config.Set("Language", JsonValue.Create(v));
            Strings.Lang = v == "auto" ? "zh-CN" : v;
        }));
        root.Children.Add(UiKit.Card(g));
        Content = UiKit.Scroll(root);
    }
}
