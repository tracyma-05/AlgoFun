using SkiaSharp;

namespace AlgoFun.FractalDrawing;

internal static class FractalPlotHelper
{
    public static int MandelbrotIterations(double cx, double cy, int maxIter)
    {
        var zx = 0.0;
        var zy = 0.0;
        for (var i = 0; i < maxIter; i++)
        {
            var zx2 = zx * zx - zy * zy + cx;
            var zy2 = 2 * zx * zy + cy;
            if (zx2 * zx2 + zy2 * zy2 > 4)
            {
                return i;
            }

            zx = zx2;
            zy = zy2;
        }

        return maxIter;
    }

    public static SKColor IterationColor(int iteration, int maxIter)
    {
        if (iteration >= maxIter)
        {
            return SKColors.Black;
        }

        var t = iteration / (float)maxIter;
        var r = (byte)(9 * (1 - t) * t * t * t * 255);
        var g = (byte)(15 * (1 - t) * (1 - t) * t * t * 255);
        var b = (byte)(8.5 * (1 - t) * (1 - t) * (1 - t) * t * 255);
        return new SKColor(r, g, b);
    }

    public static void PlotEscapeTime(SKCanvas canvas, int width, int height, int maxIter,
        Func<double, double, (double cx, double cy)> mapPixel)
    {
        using var paint = new SKPaint { IsAntialias = false };
        for (var px = 0; px < width; px++)
        {
            for (var py = 0; py < height; py++)
            {
                var (cx, cy) = mapPixel(px, py);
                var iter = MandelbrotIterations(cx, cy, maxIter);
                paint.Color = IterationColor(iter, maxIter);
                canvas.DrawPoint(px, py, paint);
            }
        }
    }
}
