using AlgoFun.Helpers;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Models.Graph;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(CantorSetRender), typeof(INextRender))]
public class CantorSetRender : NextRenderBase
{
    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear();

        var margin = Width * 0.08f;
        DrawCantor(canvas, margin, Height * 0.45f, Width - margin * 2, 0);
    }

    private void DrawCantor(SKCanvas canvas, float x, float y, float segmentWidth, int depth)
    {
        if (segmentWidth < 1)
        {
            return;
        }

        if (depth >= ExpectDepth)
        {
            VisualizationHelper.DrawLine(canvas, new NextLine
            {
                X = x,
                Y = y,
                X2 = x + segmentWidth,
                Y2 = y
            });
            return;
        }

        var third = segmentWidth / 3;
        DrawCantor(canvas, x, y, third, depth + 1);
        DrawCantor(canvas, x + third * 2, y, third, depth + 1);
    }
}
