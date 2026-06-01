namespace AlgoFun.DataStructures.Visual;

public static class MultiWayTreeLayoutHelper
{
    public static (int Width, int Height) LayoutByBreadthFirst<TNode>(
        TNode? root,
        Func<TNode, IEnumerable<TNode>> getChildren,
        Action<TNode, int, int, int> setLayout,
        int rowHeight = 88,
        int minNodeGap = 100) where TNode : class
    {
        if (root == null) return (900, 520);

        var levels = new List<List<TNode>>();
        var queue = new Queue<(TNode Node, int Level)>();
        queue.Enqueue((root, 0));
        while (queue.Count > 0)
        {
            var (node, level) = queue.Dequeue();
            while (levels.Count <= level)
            {
                levels.Add([]);
            }

            levels[level].Add(node);
            foreach (var child in getChildren(node))
            {
                queue.Enqueue((child, level + 1));
            }
        }

        var points = new List<(int X, int Y)>();
        var maxCount = levels.Max(l => l.Count);
        var canvasWidth = Math.Max(900, maxCount * minNodeGap + TreeLayoutHelper.SidePadding * 2);

        for (var level = 0; level < levels.Count; level++)
        {
            var nodes = levels[level];
            var slotWidth = canvasWidth / (double)(nodes.Count + 1);
            for (var i = 0; i < nodes.Count; i++)
            {
                var x = (int)((i + 1) * slotWidth);
                var y = TreeLayoutHelper.TopPadding + level * rowHeight;
                setLayout(nodes[i], x, y, level);
                points.Add((x, y));
            }
        }

        return TreeLayoutHelper.ComputeBoundsFromPoints(points);
    }
}
