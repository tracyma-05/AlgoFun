using AlgoFun.Helpers;
using AlgoFun.Models.Graph;
using SkiaSharp;

namespace AlgoFun.FractalDrawing;

internal static class LSystemRenderHelper
{
    public static void Draw(SKCanvas canvas, int width, int height, LSystemDefinition definition, int iterations)
    {
        var expanded = LSystemEngine.Expand(definition, iterations);
        var lines = LSystemEngine.GetLines(
            expanded,
            definition.InitialDirection,
            definition.TurnAngle,
            1.0,
            definition.DrawSymbols);

        if (lines.Count == 0)
        {
            return;
        }

        var minX = lines.Min(line => Math.Min(line.X1, line.X2));
        var maxX = lines.Max(line => Math.Max(line.X1, line.X2));
        var minY = lines.Min(line => Math.Min(line.Y1, line.Y2));
        var maxY = lines.Max(line => Math.Max(line.Y1, line.Y2));

        var modelWidth = Math.Max(maxX - minX, 1e-6);
        var modelHeight = Math.Max(maxY - minY, 1e-6);
        var margin = Math.Min(width, height) * 0.08f;
        var scale = Math.Min((width - margin * 2) / modelWidth, (height - margin * 2) / modelHeight);

        foreach (var line in lines)
        {
            VisualizationHelper.DrawLine(canvas, new NextLine
            {
                X = (float)((line.X1 - minX) * scale + margin),
                Y = (float)(height - margin - (line.Y1 - minY) * scale),
                X2 = (float)((line.X2 - minX) * scale + margin),
                Y2 = (float)(height - margin - (line.Y2 - minY) * scale)
            });
        }
    }
}
