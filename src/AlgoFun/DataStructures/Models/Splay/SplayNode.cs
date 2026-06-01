using SkiaSharp;

namespace AlgoFun.DataStructures.Models.Splay;

public class SplayNode
{
    public int Key { get; set; }
    public SplayNode? Left { get; set; }
    public SplayNode? Right { get; set; }

    public SKColor CircleColor { get; set; } = SKColors.SteelBlue;

    public int X { get; set; }
    public int Y { get; set; }
    public int Level { get; set; }

    public SplayNode(int key) => Key = key;
}
