using System.Collections.Generic;
using Microsoft.UI.Xaml.Controls;
namespace MouseInk.App.Views;

public sealed class CopyMenuPage : ContentControl
{
    public CopyMenuPage()
    {
        Content = new ListEditorPage("ClipboardManager.Menu", "快捷菜单", "两次 Ctrl+C 弹出的快捷操作菜单（Name 为空=分隔线）", new List<string> { "Name", "Actions", "Valid" });
    }
}
