using AlgoFun.Infrastructures.Attributes;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(JuliaSetRender), typeof(INextRender))]
public class JuliaSetRender : NextRenderBase
{
    private const double JuliaReal = -0.8;
    private const double JuliaImag = 0.156;

    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear(SKColors.Black);

        var maxIter = Math.Clamp(ExpectDepth * 12, 32, 512);
        const double xMin = -1.5;
        const double xMax = 1.5;
        const double yMin = -1.5;
        const double yMax = 1.5;

        using var paint = new SKPaint { IsAntialias = false };
        for (var px = 0; px < Width; px++)
        {
            for (var py = 0; py < Height; py++)
            {
                var zx = xMin + (xMax - xMin) * px / Math.Max(Width - 1, 1);
                var zy = yMin + (yMax - yMin) * py / Math.Max(Height - 1, 1);
                var iter = JuliaIterations(zx, zy, maxIter);
                paint.Color = FractalPlotHelper.IterationColor(iter, maxIter);
                canvas.DrawPoint(px, py, paint);
            }
        }
    }

    private static int JuliaIterations(double zx0, double zy0, int maxIter)
    {
        var zx = zx0;
        var zy = zy0;
        for (var i = 0; i < maxIter; i++)
        {
            var zx2 = zx * zx - zy * zy + JuliaReal;
            var zy2 = 2 * zx * zy + JuliaImag;
            if (zx2 * zx2 + zy2 * zy2 > 4)
            {
                return i;
            }

            zx = zx2;
            zy = zy2;
        }

        return maxIter;
    }
}
