using AlgoFun.DataStructures.Models.BPlus;
using AlgoFun.DataStructures.Visual;
using AlgoFun.Enums;
using AlgoFun.Extensions;
using AlgoFun.Renders;
using SkiaSharp;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.DataStructures.DataRenders;

public class BPlusTreeRender : LemonBaseRender<BPlusTree>, ITransientDependency
{
    public override event EventHandler? RefreshRequested;
    public override ICollection<int> Keys { get; set; } = new List<int>();

    private bool _reInit;
    public override bool ReInit
    {
        get => _reInit;
        set
        {
            if (_reInit == value) return;
            _reInit = value;
            RefreshRequested?.Invoke(this, EventArgs.Empty);
        }
    }

    private int _delay;
    public override int Delay
    {
        get => _delay;
        set
        {
            if (_delay == value) return;
            _delay = value;
            RefreshRequested?.Invoke(this, EventArgs.Empty);
        }
    }

    private bool _isDebug;
    public override bool IsDebug
    {
        get => _isDebug;
        set
        {
            if (_isDebug == value) return;
            _isDebug = value;
            RefreshRequested?.Invoke(this, EventArgs.Empty);
        }
    }

    public override Task AddAsync(int key)
    {
        if (!Keys.Contains(key)) Keys.Add(key);
        CoreData.Insert(key, IsDebug);
        RefreshRequested?.Invoke(this, EventArgs.Empty);
        return Task.CompletedTask;
    }

    public override Task<bool> Contains(int key)
    {
        return Task.FromResult(CoreData.Contains(key, IsDebug));
    }

    public override Task RemoveAsync(int key)
    {
        Keys.Remove(key);
        CoreData.Remove(key, IsDebug);
        RefreshRequested?.Invoke(this, EventArgs.Empty);
        return Task.CompletedTask;
    }

    public override bool IsEmpty() => CoreData.IsEmpty;

    public override void DrawInCanvas(SKCanvas canvas, SKImageInfo info)
    {
        if (CoreData.Root == null) return;

        if (!CoreData.Root.IsLeaf)
        {
            DrawInternalTree(canvas, CoreData.Root);
        }

        DrawLeafChain(canvas, CoreData.LeafHead);
    }

    private static void DrawInternalTree(SKCanvas canvas, BPlusNode node)
    {
        if (node.IsLeaf) return;

        var self = ToPoint(node);
        canvas.DrawLemonCircle(self);

        foreach (var child in node.Children)
        {
            if (!child.IsLeaf)
            {
                DrawInternalTree(canvas, child);
            }

            DrawEdge(canvas, self, ToPoint(child));
        }
    }

    private static void DrawLeafChain(SKCanvas canvas, BPlusNode? leafHead)
    {
        LemonSKPoint? prev = null;
        var leaf = leafHead;
        while (leaf != null)
        {
            var point = ToPoint(leaf);
            canvas.DrawLemonCircle(point);
            if (prev != null)
            {
                canvas.DrawLemonLine(prev, point, LinePathEffect.Dash);
            }

            prev = point;
            leaf = leaf.Next;
        }
    }

    public override void InitCanvasData(SKCanvas canvas, SKImageInfo info)
    {
        if (CoreData.Root == null)
        {
            CanvasWidth = 900;
            CanvasHeight = 520;
            return;
        }

        if (CoreData.Root.IsLeaf)
        {
            LayoutSingleLeaf(CoreData.Root);
            (CanvasWidth, CanvasHeight) = TreeLayoutHelper.ComputeBoundsFromPoints([(CoreData.Root.X, CoreData.Root.Y)]);
            return;
        }

        var internalLevels = GetInternalLevelCount(CoreData.Root);
        var leafY = TreeLayoutHelper.TopPadding + internalLevels * TreeLayoutHelper.RowHeight;
        LayoutLeafChain(leafY);
        PositionInternalOverChildren(CoreData.Root, 0);
        var points = CollectAllPoints();
        (CanvasWidth, CanvasHeight) = TreeLayoutHelper.ComputeBoundsFromPoints(points, 900, 480);
    }

    public override void InitRawData()
    {
        if (ReInit && Keys.Any())
        {
            CoreData = new BPlusTree();
            foreach (var key in Keys.OrderBy(k => k))
            {
                CoreData.Insert(key, false);
            }

            ReInit = false;
        }
        else if (CoreData.IsEmpty)
        {
            for (var i = 0; i < InitCount; i++)
            {
                var random = Random.Next(RangeMin, RangeMax);
                CoreData.Insert(random, false);
                Keys.Add(random);
            }
        }
    }

    /// <summary>内部节点层数（根为内部时至少 1）。</summary>
    private static int GetInternalLevelCount(BPlusNode node)
    {
        if (node.IsLeaf) return 0;
        var childDepths = node.Children
            .Where(c => !c.IsLeaf)
            .Select(GetInternalLevelCount)
            .ToList();
        return 1 + (childDepths.Count > 0 ? childDepths.Max() : 0);
    }

    private static void LayoutSingleLeaf(BPlusNode leaf)
    {
        leaf.X = 450;
        leaf.Y = TreeLayoutHelper.TopPadding + TreeLayoutHelper.RowHeight;
        leaf.Level = 0;
    }

    /// <summary>按叶链表顺序水平排列（键有序），作为子树锚点。</summary>
    private void LayoutLeafChain(int leafY)
    {
        var x = TreeLayoutHelper.SidePadding + 60;
        var leaf = CoreData.LeafHead;
        var leafLevel = GetInternalLevelCount(CoreData.Root!);
        while (leaf != null)
        {
            leaf.X = x;
            leaf.Y = leafY;
            leaf.Level = leafLevel;
            x += Math.Max(96, leaf.Keys.Count * 38 + 48);
            leaf = leaf.Next;
        }
    }

    /// <summary>后序：先定位子节点，再居中父内部节点，避免连线交叉。</summary>
    private static void PositionInternalOverChildren(BPlusNode node, int depth)
    {
        if (node.IsLeaf) return;

        foreach (var child in node.Children)
        {
            if (!child.IsLeaf)
            {
                PositionInternalOverChildren(child, depth + 1);
            }
        }

        var minX = node.Children.Min(c => c.X);
        var maxX = node.Children.Max(c => c.X);
        node.X = (minX + maxX) / 2;
        node.Y = TreeLayoutHelper.TopPadding + depth * TreeLayoutHelper.RowHeight;
        node.Level = depth;
    }

    private List<(int X, int Y)> CollectAllPoints()
    {
        var points = new List<(int, int)>();
        CollectPoints(CoreData.Root, points);
        var leaf = CoreData.LeafHead;
        while (leaf != null)
        {
            points.Add((leaf.X, leaf.Y));
            leaf = leaf.Next;
        }

        return points;
    }

    private static void CollectPoints(BPlusNode? node, List<(int X, int Y)> points)
    {
        if (node == null || node.IsLeaf) return;
        points.Add((node.X, node.Y));
        foreach (var child in node.Children)
        {
            CollectPoints(child, points);
        }
    }

    private static void DrawEdge(SKCanvas canvas, LemonSKPoint from, LemonSKPoint to)
    {
        var start = new LemonSKPoint { X = from.X, Y = from.Y + 22, LineColor = SKColors.Gray, CircleColor = from.CircleColor, TextColor = SKColors.White };
        var end = new LemonSKPoint { X = to.X, Y = to.Y - 22, LineColor = SKColors.Gray, CircleColor = to.CircleColor, TextColor = SKColors.White };
        canvas.DrawLemonLine(start, end);
    }

    private static LemonSKPoint ToPoint(BPlusNode node) => new()
    {
        X = node.X,
        Y = node.Y,
        Key = node.Keys.FirstOrDefault(),
        Label = node.DisplayLabel,
        CircleColor = node.CircleColor,
        LineColor = SKColors.Gray,
        TextColor = SKColors.White
    };
}
