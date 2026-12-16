using Microsoft.UI.Xaml.Controls;
using System.Collections.Generic;

namespace MouseInk.App.Views;

public sealed class CustomMatchPage : ContentControl
{
    public CustomMatchPage()
    {
        Content = new ListEditorPage("MatchCustom", "自定义匹配", "按程序覆盖配置（Name / Match / List）", new List<string> { "Name", "Match", "List" });
    }
}
