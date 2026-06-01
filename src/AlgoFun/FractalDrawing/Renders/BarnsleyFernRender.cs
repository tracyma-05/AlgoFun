using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Models.Graph;
using AlgoFun.Helpers;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(BarnsleyFernRender), typeof(INextRender))]
public class BarnsleyFernRender : NextRenderBase
{
    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear(SKColors.Black);

        var pointCount = Math.Min(120_000, 8_000 * Math.Max(ExpectDepth, 1));
        var x = 0.0;
        var y = 0.0;
        var random = new Random(42);

        for (var i = 0; i < pointCount; i++)
        {
            var r = random.NextDouble();
            double nx;
            double ny;
            if (r < 0.01)
            {
                nx = 0;
                ny = 0.16 * y;
            }
            else if (r < 0.86)
            {
                nx = 0.85 * x + 0.04 * y;
                ny = -0.04 * x + 0.85 * y + 1.6;
            }
            else if (r < 0.93)
            {
                nx = 0.2 * x - 0.26 * y;
                ny = 0.23 * x + 0.22 * y + 1.6;
            }
            else
            {
                nx = -0.15 * x + 0.28 * y;
                ny = 0.26 * x + 0.24 * y + 0.44;
            }

            x = nx;
            y = ny;

            if (i < 20)
            {
                continue;
            }

            var px = (float)(Width * 0.48 + x * Width * 0.045);
            var py = (float)(Height * 0.98 - y * Height * 0.045);
            VisualizationHelper.FillRect(canvas, new NextRectangle
            {
                X = (int)px,
                Y = (int)py,
                Width = 1,
                Height = 1,
                SKColor = SKColors.LimeGreen
            });
        }
    }
}
