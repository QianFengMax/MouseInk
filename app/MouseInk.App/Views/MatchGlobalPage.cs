using System.Collections.Generic;
using Microsoft.UI.Xaml.Controls;
namespace MouseInk.App.Views;

public sealed class MatchGlobalPage : ContentControl
{
    public MatchGlobalPage()
    {
        Content = new ListEditorPage("MatchGlobal", "全局手势", "所有程序通用的手势动作（Sign 匹配）", new List<string> { "Sign", "Name", "Actions", "Valid" });
    }
}
