namespace AlgoFun.DataStructures.Visual;

public static class TreeLayoutHelper
{
    public const int NodeRadius = 20;
    public const int TopPadding = 40;
    public const int RowHeight = 72;
    public const int SidePadding = 48;
    public const int HorizontalGap = 52;

    public static int GetHeapLevel(int index) =>
        index <= 0 ? 0 : (int)Math.Floor(Math.Log2(index + 1));

    /// <summary>按完全二叉树网格定位（每层使用满宽度槽位，父节点居中于子节点上方）。</summary>
    public static void LayoutHeapByIndex(int index, int totalCount, int canvasWidth, out int x, out int y)
    {
        _ = totalCount;
        var level = GetHeapLevel(index);
        var levelStart = (1 << level) - 1;
        var indexInLevel = index - levelStart;
        var slotsInFullLevel = 1 << level;
        var slotWidth = canvasWidth / (double)(slotsInFullLevel + 1);
        x = (int)((indexInLevel + 1) * slotWidth);
        y = TopPadding + level * RowHeight;
    }

    public static int EstimateHeapCanvasWidth(int nodeCount)
    {
        if (nodeCount <= 0) return 900;
        var bottomLevel = GetHeapLevel(nodeCount - 1);
        var slotsOnBottom = 1 << bottomLevel;
        return Math.Max(900, Math.Min(3200, slotsOnBottom * HorizontalGap + SidePadding * 2));
    }

    /// <summary>中序遍历布局二叉树，避免边交叉、层级对齐。</summary>
    public static (int Width, int Height) LayoutBinaryTreeInOrder<TNode>(
        TNode? root,
        Func<TNode, TNode?> getLeft,
        Func<TNode, TNode?> getRight,
        Action<TNode, int, int, int> setLayout) where TNode : class
    {
        if (root == null) return (900, 520);

        var xIndex = 0;
        var maxDepth = 0;
        var points = new List<(int X, int Y)>();

        void Visit(TNode? node, int depth)
        {
            if (node == null) return;
            Visit(getLeft(node), depth + 1);
            var x = SidePadding + xIndex * HorizontalGap;
            var y = TopPadding + depth * RowHeight;
            setLayout(node, x, y, depth);
            points.Add((x, y));
            maxDepth = Math.Max(maxDepth, depth);
            xIndex++;
            Visit(getRight(node), depth + 1);
        }

        Visit(root, 0);
        return ComputeBoundsFromPoints(points);
    }

    public static (int Width, int Height) ComputeBoundsFromPoints(
        IEnumerable<(int X, int Y)> points,
        int minWidth = 900,
        int minHeight = 480)
    {
        var list = points.ToList();
        if (list.Count == 0)
        {
            return (minWidth, minHeight);
        }

        var maxX = list.Max(p => p.X) + SidePadding + NodeRadius * 2;
        var maxY = list.Max(p => p.Y) + SidePadding + NodeRadius * 2;
        return (Math.Max(minWidth, maxX), Math.Max(minHeight, maxY));
    }
}
