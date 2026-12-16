using Microsoft.UI.Xaml.Controls;
using System.Collections.Generic;

namespace MouseInk.App.Views;

public sealed class HotkeyPage : ContentControl
{
    public HotkeyPage()
    {
        Content = new ListEditorPage("Hotkeys", "全局热键", "快捷键绑定动作（Keys / Name / Actions / Valid）", new List<string> { "Keys", "Name", "Actions", "Valid" });
    }
}
