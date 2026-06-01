using SkiaSharp;

namespace AlgoFun.Graph.Renders;

public interface IGraphRender
{
    void PaintSurface(SKSurface surface, SKImageInfo info);
    event EventHandler? RefreshRequested;

    void MouseMove(SKPoint sKPoint);
    void MouseLeftButtonDown(SKPoint sKPoint);
    void MouseLeftButtonUp(SKPoint sKPoint);
    void MouseRightButtonDown(SKPoint sKPoint);
    void MouseWheel(SKPoint sKPoint);
    int Width { get; set; }
    int Height { get; set; }
    int Delay { get; set; }
    string GraphString { get; set; }

    Task DfsAsync(CancellationToken cancellationToken);

    Task BfsAsync(CancellationToken cancellationToken);

    Task SingleSourcePathAsync();

    IEnumerable<int> GetPre();

    IEnumerable<int> GetPost();

    IEnumerable<int> GetBfsOrder();

    void Load();

    void Reset();

    int GetCcCount();
}
