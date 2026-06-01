using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

public abstract class NextRenderBase : INextRender
{
    public event EventHandler? RefreshRequested;

    private int _expectDepth;
    public int ExpectDepth
    {
        get => _expectDepth;
        set
        {
            if (_expectDepth != value)
            {
                _expectDepth = value;
                RefreshRequested?.Invoke(this, EventArgs.Empty);
            }
        }
    }

    private int _width;
    public int Width
    {
        get => _width;
        set
        {
            if (_width != value)
            {
                _width = value;
                RefreshRequested?.Invoke(this, EventArgs.Empty);
            }
        }
    }

    private int _height;
    public int Height
    {
        get => _height;
        set
        {
            if (_height != value)
            {
                _height = value;
                RefreshRequested?.Invoke(this, EventArgs.Empty);
            }
        }
    }

    public abstract void PaintSurface(SKSurface surface, SKImageInfo info);
}
