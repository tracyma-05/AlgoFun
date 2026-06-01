using AlgoFun.DataStructures.Models.Heap;
using AlgoFun.DataStructures.Visual;
using static AlgoFun.DataStructures.Visual.TreeLayoutHelper;
using AlgoFun.Extensions;
using AlgoFun.Renders;
using SkiaSharp;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.DataStructures.DataRenders;

public class MaxHeapRender : LemonBaseRender<MaxHeap>, ITransientDependency
{
    private MaxHeapNode? _visualRoot;

    public override event EventHandler? RefreshRequested;
    public override ICollection<int> Keys { get; set; } = new HashSet<int>();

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

    public IReadOnlyList<int> GetHeapArray() => CoreData.Items;

    public override async Task AddAsync(int key)
    {
        await CoreData.Add(key, Delay, IsDebug, RefreshRequested);
        SyncKeys();
        RefreshRequested?.Invoke(this, EventArgs.Empty);
    }

    public override async Task<bool> Contains(int key)
    {
        return await CoreData.Contains(key, Delay, IsDebug, RefreshRequested);
    }

    public async Task ExtractMaxAsync()
    {
        if (CoreData.IsEmpty) return;

        await CoreData.ExtractMax(Delay, IsDebug, RefreshRequested);
        SyncKeys();
        RefreshRequested?.Invoke(this, EventArgs.Empty);
    }

    public override async Task RemoveAsync(int key)
    {
        if (CoreData.IsEmpty) return;

        if (CoreData.Items.Contains(key) && CoreData.Items[0] != key)
        {
            var list = CoreData.Items.ToList();
            list.Remove(key);
            CoreData.Load(list);
            SyncKeys();
            RefreshRequested?.Invoke(this, EventArgs.Empty);
            return;
        }

        await ExtractMaxAsync();
    }

    private void SyncKeys()
    {
        Keys = new HashSet<int>(CoreData.Items);
    }

    public override bool IsEmpty() => CoreData.IsEmpty;

    public override void DrawInCanvas(SKCanvas canvas, SKImageInfo info)
    {
        if (_visualRoot == null) return;

        var queue = new Queue<MaxHeapNode>();
        queue.Enqueue(_visualRoot);
        while (queue.Count > 0)
        {
            var node = queue.Dequeue();
            var drawNode = new LemonSKPoint
            {
                X = node.X,
                Y = node.Y,
                Key = node.Key,
                CircleColor = node.CircleSKColor,
                LineColor = SKColors.Gray,
                TextColor = SKColors.White
            };

            canvas.DrawLemonCircle(drawNode);
            DrawHeapIndex(canvas, node);

            if (node.Left != null)
            {
                queue.Enqueue(node.Left);
                canvas.DrawLemonLine(drawNode, ToPoint(node.Left));
            }

            if (node.Right != null)
            {
                queue.Enqueue(node.Right);
                canvas.DrawLemonLine(drawNode, ToPoint(node.Right));
            }
        }
    }

    public override void InitCanvasData(SKCanvas canvas, SKImageInfo info)
    {
        _visualRoot = CoreData.BuildVisualRoot();
        var count = CoreData.Items.Count;
        if (_visualRoot == null || count == 0)
        {
            CanvasWidth = 900;
            CanvasHeight = 520;
            return;
        }

        var canvasWidth = EstimateHeapCanvasWidth(count);
        var points = new List<(int X, int Y)>();
        var queue = new Queue<(MaxHeapNode Node, int Index)>();
        queue.Enqueue((_visualRoot, 0));

        while (queue.Count > 0)
        {
            var (node, index) = queue.Dequeue();
            LayoutHeapByIndex(index, count, canvasWidth, out var x, out var y);
            node.X = x;
            node.Y = y;
            node.Level = GetHeapLevel(index);
            points.Add((x, y));

            if (node.Left != null)
            {
                queue.Enqueue((node.Left, index * 2 + 1));
            }

            if (node.Right != null)
            {
                queue.Enqueue((node.Right, index * 2 + 2));
            }
        }

        (CanvasWidth, CanvasHeight) = ComputeBoundsFromPoints(points, canvasWidth, TopPadding + (GetHeapLevel(count - 1) + 1) * RowHeight + SidePadding);
    }

    public override async void InitRawData()
    {
        if (ReInit && Keys.Any())
        {
            CoreData = new MaxHeap();
            CoreData.Load(Keys);
            SyncKeys();
            ReInit = false;
        }
        else if (CoreData.IsEmpty)
        {
            for (var i = 0; i < InitCount; i++)
            {
                var random = Random.Next(RangeMin, RangeMax);
                await CoreData.Add(random, Delay, IsDebug, RefreshRequested);
            }

            SyncKeys();
        }
    }

    private static void DrawHeapIndex(SKCanvas canvas, MaxHeapNode node)
    {
        using var paint = new SKPaint
        {
            Color = SKColors.LightGray,
            TextSize = 11,
            IsAntialias = true,
            TextAlign = SKTextAlign.Center
        };
        canvas.DrawText($"[{node.Index}]", node.X, node.Y + 34, paint);
    }

    private static LemonSKPoint ToPoint(MaxHeapNode node) => new()
    {
        X = node.X,
        Y = node.Y,
        Key = node.Key,
        CircleColor = node.CircleSKColor,
        LineColor = SKColors.Gray,
        TextColor = SKColors.White
    };
}
