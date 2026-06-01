using SkiaSharp;

namespace AlgoFun.Helpers;

public static class SKCanvasDrawExtension
{
    public static void PutImage(this SKCanvas canvas, int x, int y, string imageUrl)
    {
        using var bitmap = SKBitmap.Decode(imageUrl);
        if (bitmap != null)
        {
            canvas.DrawBitmap(bitmap, x, y);
        }
    }
}
