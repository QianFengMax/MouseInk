namespace MouseInk.App.Views;

/// <summary>按程序定制配置页。</summary>
public sealed partial class CustomMatchPage : JsonEditorPage
{
    public CustomMatchPage() : base("MatchCustom", "按程序定制", "为特定程序覆盖配置。配置结构：[{ exe: \"chrome.exe\", config: { ... } }]") { }
}
