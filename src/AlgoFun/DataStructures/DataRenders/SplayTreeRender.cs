using AlgoFun.DataStructures.Models.Splay;
using AlgoFun.DataStructures.Visual;
using static AlgoFun.DataStructures.Visual.TreeLayoutHelper;
using AlgoFun.Extensions;
using AlgoFun.Renders;
using SkiaSharp;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.DataStructures.DataRenders;

public class SplayTreeRender : LemonBaseRender<SplayTree>, ITransientDependency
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

    public override async Task AddAsync(int key)
    {
        if (!Keys.Contains(key)) Keys.Add(key);
        await CoreData.InsertAsync(key, Delay, IsDebug, RefreshRequested);
        RefreshRequested?.Invoke(this, EventArgs.Empty);
    }

    public override async Task<bool> Contains(int key)
    {
        var found = await CoreData.ContainsAsync(key, Delay, IsDebug, RefreshRequested);
        RefreshRequested?.Invoke(this, EventArgs.Empty);
        return found;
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
        var root = CoreData.Root;
        if (root == null) return;

        var queue = new Queue<SplayNode>();
        queue.Enqueue(root);
        while (queue.Count > 0)
        {
            var node = queue.Dequeue();
            var drawNode = ToPoint(node);
            canvas.DrawLemonCircle(drawNode);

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
        var root = CoreData.Root;
        if (root == null)
        {
            CanvasWidth = 900;
            CanvasHeight = 520;
            return;
        }

        (CanvasWidth, CanvasHeight) = LayoutBinaryTreeInOrder(
            root,
            n => n.Left,
            n => n.Right,
            (n, x, y, level) =>
            {
                n.X = x;
                n.Y = y;
                n.Level = level;
            });
    }

    public override void InitRawData()
    {
        if (ReInit && Keys.Any())
        {
            CoreData = new SplayTree();
            foreach (var key in Keys.OrderBy(k => k))
            {
                CoreData.InsertWithoutAnimation(key);
            }

            ReInit = false;
        }
        else if (CoreData.IsEmpty)
        {
            for (var i = 0; i < InitCount; i++)
            {
                var random = Random.Next(RangeMin, RangeMax);
                CoreData.InsertWithoutAnimation(random);
                Keys.Add(random);
            }
        }
    }

    private static LemonSKPoint ToPoint(SplayNode node) => new()
    {
        X = node.X,
        Y = node.Y,
        Key = node.Key,
        CircleColor = node.CircleColor,
        LineColor = SKColors.Gray,
        TextColor = SKColors.White
    };
}
