using SkiaSharp;

namespace AlgoFun.Graph.Models;

public class Edge
{
    public int From { get; set; }

    public int To { get; set; }

    public SKColor LineColor { get; set; } = SKColors.Gray;

    public ArrowType ArrowType { get; set; } = ArrowType.None;
}
