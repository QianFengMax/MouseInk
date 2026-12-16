namespace MouseInk.App.Views;

/// <summary>全局热键配置页。</summary>
public sealed partial class HotkeyPage : JsonEditorPage
{
    public HotkeyPage() : base("Hotkeys", "全局热键", "快捷键绑定动作。配置结构：[{ Valid, Keys: \"Ctrl+PrtSc\", Name, Actions }]") { }
}
