using AlgoFun.DataStructures.Visual;
using AlgoFun.Extensions;
using SkiaSharp;

namespace AlgoFun.Renders;

public abstract class LemonBaseRender<T> : ILemonRender where T : new()
{
    public abstract event EventHandler? RefreshRequested;

    public Random Random { get; set; } = new();
    public T CoreData { get; set; } = new();
    public virtual int InitCount { get; set; } = 15;
    public virtual int RangeMin { get; set; } = 0;
    public virtual int RangeMax { get; set; } = 100;
    public virtual bool IsAnimating { get; set; }
    public virtual LemonSKPoint? AnimatingPoint { get; set; }

    public virtual void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        InitRawData();
        var canvas = surface.Canvas;
        canvas.Clear();

        InitCanvasData(canvas, info);
        DrawInCanvas(canvas, info);

        if (IsAnimating && AnimatingPoint != null)
        {
            canvas.DrawLemonCircle(AnimatingPoint);
        }
    }

    public abstract void InitRawData();

    public abstract void InitCanvasData(SKCanvas canvas, SKImageInfo info);

    public abstract void DrawInCanvas(SKCanvas canvas, SKImageInfo info);

    public abstract Task AddAsync(int key);
    public abstract Task RemoveAsync(int key);
    public abstract Task<bool> Contains(int key);
    public abstract bool IsEmpty();

    public abstract ICollection<int> Keys { get; set; }

    public int CanvasWidth { get; protected set; } = 900;
    public int CanvasHeight { get; protected set; } = 520;

    public abstract bool ReInit { get; set; }
    public abstract int Delay { get; set; }
    public abstract bool IsDebug { get; set; }
}
