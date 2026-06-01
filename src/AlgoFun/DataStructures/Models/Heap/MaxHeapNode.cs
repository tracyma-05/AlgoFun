using SkiaSharp;

namespace AlgoFun.DataStructures.Models.Heap;

public class MaxHeapNode
{
    public int Key { get; set; }
    public int Index { get; set; }
    public SKColor CircleSKColor { get; set; } = SKColors.SeaGreen;

    public MaxHeapNode? Left { get; set; }
    public MaxHeapNode? Right { get; set; }

    public int Level { get; set; }
    public int X { get; set; }
    public int Y { get; set; }
}
