using AlgoFun.DataStructures.Models.TT;
using AlgoFun.DataStructures.Visual;
using AlgoFun.Extensions;
using AlgoFun.Renders;
using SkiaSharp;
using static AlgoFun.DataStructures.Visual.MultiWayTreeLayoutHelper;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.DataStructures.DataRenders;

public class TwoThreeTreeRender : LemonBaseRender<TwoThreeTree>, ITransientDependency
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
        DrawTree(canvas, CoreData.Root);
    }

    public override void InitCanvasData(SKCanvas canvas, SKImageInfo info)
    {
        (CanvasWidth, CanvasHeight) = LayoutByBreadthFirst(
            CoreData.Root,
            n => n.Children,
            (n, x, y, level) =>
            {
                n.X = x;
                n.Y = y;
                n.Level = level;
            },
            minNodeGap: 110);
    }

    public override void InitRawData()
    {
        if (ReInit && Keys.Any())
        {
            CoreData = new TwoThreeTree();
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

    private static void DrawTree(SKCanvas canvas, TwoThreeNode? node)
    {
        if (node == null) return;

        var self = ToPoint(node);
        canvas.DrawLemonCircle(self);

        foreach (var child in node.Children)
        {
            DrawTree(canvas, child);
            var childPoint = ToPoint(child);
            DrawEdge(canvas, self, childPoint);
        }
    }

    private static void DrawEdge(SKCanvas canvas, LemonSKPoint from, LemonSKPoint to)
    {
        var start = new LemonSKPoint
        {
            X = from.X,
            Y = from.Y + 22,
            LineColor = SKColors.Gray,
            CircleColor = from.CircleColor,
            TextColor = from.TextColor
        };
        var end = new LemonSKPoint
        {
            X = to.X,
            Y = to.Y - 22,
            LineColor = SKColors.Gray,
            CircleColor = to.CircleColor,
            TextColor = to.TextColor
        };
        canvas.DrawLemonLine(start, end);
    }

    private static LemonSKPoint ToPoint(TwoThreeNode node) => new()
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
