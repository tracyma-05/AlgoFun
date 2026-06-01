using AlgoFun.Helpers;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Models.Graph;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(SierpinskiCarpetRender), typeof(INextRender))]
public class SierpinskiCarpetRender : NextRenderBase
{
    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear();

        DrawFractal(canvas, 0, 0, Width, Height, 0);
    }

    private void DrawFractal(SKCanvas canvas, int x, int y, int w, int h, int depth)
    {
        if (w <= 1 || h <= 1) return;

        var w_3 = w / 3;
        var h_3 = h / 3;

        if (depth == ExpectDepth)
        {
            var rect = new NextRectangle
            {
                Height = h_3,
                Width = w_3,
                X = x + w_3,
                Y = y + h_3,
            };

            VisualizationHelper.FillRect(canvas, rect);
            return;
        }

        for (var i = 0; i < 3; i++)
        {
            for (var j = 0; j < 3; j++)
            {
                if (i == 1 && j == 1)
                {
                    var rect = new NextRectangle
                    {
                        Height = h_3,
                        Width = w_3,
                        X = x + w_3,
                        Y = y + h_3,
                    };

                    VisualizationHelper.FillRect(canvas, rect);
                }
                else
                {
                    DrawFractal(canvas, x + i * w_3, y + j * h_3, w_3, h_3, depth + 1);
                }
            }
        }
    }
}
