using AlgoFun.DataStructures.Models.BST;
using AlgoFun.DataStructures.Visual;
using static AlgoFun.DataStructures.Visual.TreeLayoutHelper;
using AlgoFun.Extensions;
using AlgoFun.Renders;
using SkiaSharp;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.DataStructures.DataRenders;

public class BSTreeRender : LemonBaseRender<BSTree<int, int>>, ITransientDependency
{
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

    public override async Task AddAsync(int key)
    {
        Keys.Add(key);
        await CoreData.Add(key, 0, Delay, IsDebug, RefreshRequested);
        RefreshRequested?.Invoke(this, EventArgs.Empty);
    }

    public override async Task<bool> Contains(int key)
    {
        return await CoreData.Contains(key, Delay, IsDebug, RefreshRequested);
    }

    public override async Task RemoveAsync(int key)
    {
        Keys.Remove(key);
        await CoreData.Remove(key, Delay, IsDebug, RefreshRequested);
        RefreshRequested?.Invoke(this, EventArgs.Empty);
    }

    public override bool IsEmpty() => CoreData.IsEmpty;

    public override void DrawInCanvas(SKCanvas canvas, SKImageInfo info)
    {
        var root = CoreData.GetRoot();
        if (root == null) return;

        var queue = new Queue<BSTNode<int, int>>();
        queue.Enqueue(root);
        while (queue.Count > 0)
        {
            var node = queue.Dequeue();
            var drawNode = new LemonSKPoint
            {
                X = node.X,
                Y = node.Y,
                Key = Convert.ToInt32(node.Key),
                CircleColor = node.CircleSKColor,
                LineColor = SKColors.Gray,
                TextColor = SKColors.White
            };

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
        var root = CoreData.GetRoot();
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

    public override async void InitRawData()
    {
        if (ReInit && Keys.Any())
        {
            CoreData = new BSTree<int, int>();
            foreach (var item in Keys)
            {
                await CoreData.Add(item, 0, Delay, IsDebug, RefreshRequested);
            }

            ReInit = false;
        }
        else if (CoreData.IsEmpty)
        {
            for (var i = 0; i < InitCount; i++)
            {
                var random = Random.Next(RangeMin, RangeMax);
                await CoreData.Add(random, 0, Delay, IsDebug, RefreshRequested);
                Keys.Add(random);
            }
        }
    }

    private static LemonSKPoint ToPoint(BSTNode<int, int> node) => new()
    {
        X = node.X,
        Y = node.Y,
        Key = Convert.ToInt32(node.Key),
        CircleColor = node.CircleSKColor,
        LineColor = SKColors.Gray,
        TextColor = SKColors.White
    };
}
