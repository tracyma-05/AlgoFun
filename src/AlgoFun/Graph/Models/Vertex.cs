using SkiaSharp;

namespace AlgoFun.Graph.Models;

public class Vertex
{
    public int VertexNumber { get; set; }

    public float X { get; set; }

    public float Y { get; set; }

    public int Radius { get; set; }

    public bool Dragged { get; set; }

    public SKColor VertexColor { get; set; } = SKColors.Blue;

    public string? Information { get; set; }

    public bool CheckPoint(SKPoint point)
    {
        var d = Math.Sqrt(Math.Pow(point.X - X, 2) + Math.Pow(point.Y - Y, 2));
        return Radius >= d;
    }
}
