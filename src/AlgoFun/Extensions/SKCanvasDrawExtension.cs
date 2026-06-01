using AlgoFun.DataStructures.Visual;
using AlgoFun.Enums;
using SkiaSharp;

namespace AlgoFun.Extensions;

public static class SKCanvasDrawExtension
{
    public static void DrawLemonCircle(this SKCanvas canvas, LemonSKPoint node)
    {
        const int radius = 20;
        using var circlePaint = new SKPaint
        {
            Color = node.CircleColor,
            Style = SKPaintStyle.Fill,
            IsAntialias = true,
            StrokeWidth = 2
        };

        if (!string.IsNullOrEmpty(node.Label))
        {
            DrawKeyNodeBox(canvas, node.X, node.Y, node.Label, node.CircleColor, node.TextColor);
            return;
        }

        canvas.DrawCircle(node.X, node.Y, radius, circlePaint);
        DrawLemonNumber(canvas, node);
    }

    public static void DrawKeyNodeBox(SKCanvas canvas, int x, int y, string label, SKColor fill, SKColor textColor)
    {
        using var fillPaint = new SKPaint
        {
            Color = fill,
            Style = SKPaintStyle.Fill,
            IsAntialias = true
        };
        using var strokePaint = new SKPaint
        {
            Color = SKColors.Gray,
            Style = SKPaintStyle.Stroke,
            StrokeWidth = 2,
            IsAntialias = true
        };
        using var textPaint = new SKPaint
        {
            Color = textColor,
            IsAntialias = true,
            TextSize = 14,
            TextAlign = SKTextAlign.Center
        };

        var bounds = new SKRect();
        textPaint.MeasureText(label, ref bounds);
        var halfW = Math.Max(28, bounds.Width / 2 + 12);
        var rect = new SKRect(x - halfW, y - 20, x + halfW, y + 20);
        canvas.DrawRoundRect(rect, 6, 6, fillPaint);
        canvas.DrawRoundRect(rect, 6, 6, strokePaint);
        canvas.DrawText(label, x, y - bounds.MidY, textPaint);
    }

    public static void DrawLemonNumber(this SKCanvas canvas, LemonSKPoint node)
    {
        using var textPaint = new SKPaint
        {
            Color = node.TextColor,
            IsAntialias = true,
            TextSize = 20,
            TextAlign = SKTextAlign.Center
        };

        var text = node.Key.ToString();
        var textBounds = new SKRect();
        textPaint.MeasureText(text, ref textBounds);
        var textX = (float)node.X;
        var textY = (float)(node.Y - textBounds.MidY);

        canvas.DrawText(text, textX, textY, textPaint);
    }

    public static void DrawLemonLine(this SKCanvas canvas, LemonSKPoint node1, LemonSKPoint node2, LinePathEffect effect = LinePathEffect.Solid)
    {
        const int radius = 20;
        var center1 = new SKPoint(node1.X, node1.Y);
        var center2 = new SKPoint(node2.X, node2.Y);

        using var linePaint = new SKPaint
        {
            Color = node1.LineColor,
            Style = SKPaintStyle.Fill,
            StrokeWidth = 2,
            StrokeCap = SKStrokeCap.Round,
            IsAntialias = true
        };

        if (effect == LinePathEffect.Dash)
        {
            linePaint.PathEffect = SKPathEffect.CreateDash([10, 5], 0);
        }

        var direction = new SKPoint(center2.X - center1.X, center2.Y - center1.Y);
        var length = SKPoint.Distance(center1, center2);
        var unitDirection = new SKPoint(direction.X / length, direction.Y / length);

        var start = new SKPoint(center1.X + unitDirection.X * radius, center1.Y + unitDirection.Y * radius);
        var end = new SKPoint(center2.X - unitDirection.X * radius, center2.Y - unitDirection.Y * radius);

        canvas.DrawLine(start, end, linePaint);
    }

    public static void DrawLemonHeight(this SKCanvas canvas, LemonSKPoint node)
    {
        using var textPaint = new SKPaint
        {
            Color = node.HeightColor,
            IsAntialias = true,
            TextSize = 10,
            TextAlign = SKTextAlign.Center
        };

        var text = node.Height.ToString();
        var textBounds = new SKRect();
        textPaint.MeasureText(text, ref textBounds);
        var textX = (float)node.X;
        var textY = (float)(node.Y - 20 - 3);

        canvas.DrawText(text, textX, textY, textPaint);
    }
}
