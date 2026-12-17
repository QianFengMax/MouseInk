using System;
using System.Threading.Tasks;
using MouseInk.App.Native;
using Windows.Graphics.Imaging;
using Windows.Media.Ocr;
using Windows.Storage.Streams;

namespace MouseInk.App.Services;

/// <summary>离线 OCR：Windows.Media.Ocr 识别 Rust 传来的 PNG 字节。</summary>
public static class OcrService
{
    public static void Recognize(byte[] png)
    {
        Task.Run(async () =>
        {
            try
            {
                using var stream = new InMemoryRandomAccessStream();
                using (var writer = new DataWriter(stream.GetOutputStreamAt(0)))
                {
                    writer.WriteBytes(png);
                    await writer.StoreAsync();
                    await writer.FlushAsync();
                    writer.DetachStream();
                }
                stream.Seek(0);
                var decoder = await BitmapDecoder.CreateAsync(stream);
                using var bitmap = await decoder.GetSoftwareBitmapAsync();
                var engine = OcrEngine.TryCreateFromUserProfileLanguages();
                if (engine == null && OcrEngine.AvailableRecognizerLanguages.Count > 0)
                    engine = OcrEngine.TryCreateFromLanguage(OcrEngine.AvailableRecognizerLanguages[0]);
                if (engine == null)
                {
                    CoreApi.OcrError("no OCR recognizer language installed");
                    return;
                }
                var result = await engine.RecognizeAsync(bitmap);
                CoreApi.OcrResult((result.Text ?? "").Trim());
            }
            catch (Exception ex)
            {
                CoreApi.OcrError(ex.Message);
            }
        });
    }
}
