using AlgoFun.Models.Graph;
using SkiaSharp;

namespace AlgoFun.Helpers;

public static class VisualizationHelper
{
    public static void FillRect(SKCanvas canvas, NextRectangle rect)
    {
        using var paint = new SKPaint
        {
            Color = rect.SKColor,
            Style = SKPaintStyle.Fill,
            IsAntialias = true,
            StrokeWidth = rect.StrokeWidth
        };

        canvas.DrawRect(rect.X, rect.Y, rect.Width, rect.Height, paint);
    }

    public static void FillTriangle(SKCanvas canvas, NextTriangle triangle)
    {
        using var paint = new SKPaint
        {
            Color = triangle.SKColor,
            Style = SKPaintStyle.Fill,
            IsAntialias = true,
            StrokeWidth = triangle.StrokeWidth,
            StrokeCap = SKStrokeCap.Round,
            IsStroke = true
        };

        using var path = new SKPath();
        path.MoveTo(triangle.X, triangle.Y);
        path.LineTo(triangle.X2, triangle.Y2);
        path.LineTo(triangle.X3, triangle.Y3);
        path.Close();

        canvas.DrawPath(path, paint);
    }

    public static void DrawLine(SKCanvas canvas, NextLine line)
    {
        using var paint = new SKPaint
        {
            Color = line.SKColor,
            Style = SKPaintStyle.Fill,
            IsAntialias = true,
            StrokeWidth = line.StrokeWidth,
            StrokeCap = SKStrokeCap.Round,
            IsStroke = true
        };

        using var path = new SKPath();
        path.MoveTo(line.X, line.Y);
        path.LineTo(line.X2, line.Y2);
        path.Close();

        canvas.DrawPath(path, paint);
    }
}
