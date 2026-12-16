using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

public sealed class KeycastPage : Page
{
    public KeycastPage()
    {
        var k = UiKit.Obj("Keycast");
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("keycast_page"), Strings.T("keycast_label")));

        var g1 = UiKit.Stack();
        g1.Children.Add(UiKit.SwitchRow(Strings.T("enable"), null, UiKit.GetB(k, "Open"), v => UiKit.SetB(k, "Open", v)));
        g1.Children.Add(UiKit.SwitchRow("忽略单个字符", "只显示带修饰键的组合键", UiKit.GetB(k, "IgnoreSingle"), v => UiKit.SetB(k, "IgnoreSingle", v)));
        root.Children.Add(UiKit.Card(g1));

        var g2 = UiKit.Stack();
        g2.Children.Add(UiKit.NumberRow("X 位置 (百分比 5-95)", UiKit.GetI(k, "X", 40), 5, 95, v => UiKit.SetI(k, "X", (int)v)));
        g2.Children.Add(UiKit.NumberRow("Y 位置 (百分比 5-95)", UiKit.GetI(k, "Y", 84), 5, 95, v => UiKit.SetI(k, "Y", (int)v)));
        g2.Children.Add(UiKit.NumberRow("按键间隔", UiKit.GetI(k, "Space", 50), 0, 200, v => UiKit.SetI(k, "Space", (int)v)));
        g2.Children.Add(UiKit.NumberRow("字体大小", UiKit.GetI(k, "FontSize", 24), 8, 72, v => UiKit.SetI(k, "FontSize", (int)v)));
        g2.Children.Add(UiKit.NumberRow("消失时间", UiKit.GetI(k, "Fade", 5), 1, 30, v => UiKit.SetI(k, "Fade", (int)v)));
        g2.Children.Add(UiKit.ColorRow("文字颜色", UiKit.GetS(k, "TextColor", "#FFFFFF"), v => UiKit.SetS(k, "TextColor", v)));
        g2.Children.Add(UiKit.ColorRow("阴影颜色", UiKit.GetS(k, "TextShadowColor", "#141414"), v => UiKit.SetS(k, "TextShadowColor", v)));
        g2.Children.Add(UiKit.ColorRow("背景颜色", UiKit.GetS(k, "BackgroundColor", "#353535"), v => UiKit.SetS(k, "BackgroundColor", v)));
        root.Children.Add(UiKit.Card(g2));

        Content = UiKit.Scroll(root);
    }
}
