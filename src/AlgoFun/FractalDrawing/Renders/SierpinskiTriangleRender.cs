using AlgoFun.Helpers;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Models.Graph;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(SierpinskiTriangleRender), typeof(INextRender))]
public class SierpinskiTriangleRender : NextRenderBase
{
    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear();

        DrawFractal(canvas, 0, Height, Width, 0);
    }

    private void DrawFractal(SKCanvas canvas, int aX, int aY, int side, int depth)
    {
        if (side <= 1)
        {
            var rect = new NextRectangle
            {
                Height = 1,
                Width = 1,
                X = aX,
                Y = aY,
            };

            VisualizationHelper.FillRect(canvas, rect);
            return;
        }

        var bX = aX + side;
        var bY = aY;

        var h = (int)(Math.Sin(Math.PI * 60.0 / 180.0) * side);
        var cX = aX + side / 2;
        var cY = aY - h;

        if (depth == ExpectDepth)
        {
            var triangle = new NextTriangle
            {
                X = aX,
                Y = aY,
                X2 = bX,
                Y2 = bY,
                X3 = cX,
                Y3 = cY,
            };

            VisualizationHelper.FillTriangle(canvas, triangle);
            return;
        }

        var abCenterX = (aX + bX) / 2;
        var abCenterY = (aY + bY) / 2;

        var acCenterX = (aX + cX) / 2;
        var acCenterY = (aY + cY) / 2;

        DrawFractal(canvas, aX, aY, side / 2, depth + 1);
        DrawFractal(canvas, abCenterX, abCenterY, side / 2, depth + 1);
        DrawFractal(canvas, acCenterX, acCenterY, side / 2, depth + 1);
    }
}
