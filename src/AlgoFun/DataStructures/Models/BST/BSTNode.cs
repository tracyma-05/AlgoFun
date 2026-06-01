using SkiaSharp;

namespace AlgoFun.DataStructures.Models.BST;

public class BSTNode<TKey, TValue> where TKey : IComparable<TKey>
{
    public TKey Key { get; set; }
    public TValue Value { get; set; }
    public SKColor CircleSKColor { get; set; } = SKColors.SteelBlue;

    public BSTNode<TKey, TValue>? Left { get; set; }
    public BSTNode<TKey, TValue>? Right { get; set; }

    public int Level { get; set; }
    public int X { get; set; }
    public int Y { get; set; }

    public BSTNode(TKey key, TValue value)
    {
        Key = key;
        Value = value;
    }
}
