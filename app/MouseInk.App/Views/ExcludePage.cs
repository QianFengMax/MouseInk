namespace MouseInk.App.Views;

/// <summary>排除列表配置页。</summary>
public sealed partial class ExcludePage : JsonEditorPage
{
    public ExcludePage() : base("Excludes", "排除列表", "列表中的程序不启用 MouseInk 功能（忽略大小写）。配置结构：[\"Photoshop.exe\"]") { }
}
