using Microsoft.UI.Xaml.Controls;
using System.Collections.Generic;

namespace MouseInk.App.Views;

public sealed class CornerPage : ContentControl
{
    public CornerPage()
    {
        Content = new ListEditorPage("HotCorner", "触发角", "鼠标移到屏幕四角时触发的动作（TopLeft/TopRight/BottomLeft/BottomRight）", new List<string> { "Name", "Valid", "Actions" });
    }
}
