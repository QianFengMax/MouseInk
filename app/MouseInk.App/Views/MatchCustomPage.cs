using System.Collections.Generic;
using Microsoft.UI.Xaml.Controls;
namespace MouseInk.App.Views;

public sealed class MatchCustomPage : ContentControl
{
    public MatchCustomPage()
    {
        Content = new ListEditorPage("MatchCustom", "特定动作", "按程序分组的手势动作（Match 列表 + List）", new List<string> { "Name", "Match", "List" });
    }
}
