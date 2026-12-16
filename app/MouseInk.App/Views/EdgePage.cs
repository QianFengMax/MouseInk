using Microsoft.UI.Xaml.Controls;
using System.Collections.Generic;

namespace MouseInk.App.Views;

public sealed class EdgePage : ContentControl
{
    public EdgePage()
    {
        Content = new ListEditorPage("WheelEdge", "边缘滚动", "屏幕四边滚动/按下时触发的动作（Left/Top/Right/Bottom）", new List<string> { "Name", "Valid", "UpActions", "DownActions", "PressActions" });
    }
}
