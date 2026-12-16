using MouseInk.App.Native;
using System;
using System.IO;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace MouseInk.App.Services;

/// <summary>配置服务：JSON 文档模型，读写 %APPDATA%\MouseInk\MouseInc.json，兼容原版字段。</summary>
public sealed class ConfigService
{
    public JsonObject Current { get; private set; } = new();
    public string FilePath => Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "MouseInk", "MouseInc.json");

    public event Action? Changed;

    public void Load()
    {
        try
        {
            if (File.Exists(FilePath))
            {
                var node = JsonNode.Parse(File.ReadAllText(FilePath)) as JsonObject;
                if (node is not null) Current = node;
            }
        }
        catch { }
        if (Current.Count == 0)
        {
            var defaults = CoreApi.GetConfigJson();
            try { Current = JsonNode.Parse(defaults) as JsonObject ?? new JsonObject(); } catch { }
            Save();
        }
        CoreApi.Init(Current.ToJsonString());
        Changed?.Invoke();
    }

    public void Save()
    {
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(FilePath)!);
            File.WriteAllText(FilePath, Current.ToJsonString(new JsonSerializerOptions { WriteIndented = true }));
        }
        catch { }
        CoreApi.SetConfigJson(Current.ToJsonString());
        Changed?.Invoke();
    }

    public JsonObject GetObject(string key)
    {
        if (Current[key] is JsonObject o) return o;
        var n = new JsonObject();
        Current[key] = n;
        return n;
    }

    public JsonArray GetArray(string key)
    {
        if (Current[key] is JsonArray a) return a;
        var n = new JsonArray();
        Current[key] = n;
        return n;
    }

    public bool GetBool(string key, bool def = false) =>
        Current[key] is JsonValue v && v.TryGetValue<bool>(out var b) ? b : def;
    public int GetInt(string key, int def = 0) =>
        Current[key] is JsonValue v && v.TryGetValue<int>(out var i) ? i : def;
    public string GetString(string key, string def = "") =>
        Current[key] is JsonValue v && v.TryGetValue<string>(out var s) ? s : def;
    public void Set(string key, JsonNode? value) { Current[key] = value; Save(); }
}
