using AlgoFun.Renders;
using SkiaSharp.Views.WPF;
using System.Windows;

namespace AlgoFun.Controls;

public class LemonSKElement : SKElement
{
    protected override void OnPaintSurface(SkiaSharp.Views.Desktop.SKPaintSurfaceEventArgs e)
    {
        Render?.PaintSurface(e.Surface, e.Info);
        ApplyContentSize();
    }

    public ILemonRender? Render
    {
        get => (ILemonRender?)GetValue(RenderProperty);
        set => SetValue(RenderProperty, value);
    }

    public static readonly DependencyProperty RenderProperty =
        DependencyProperty.Register(nameof(Render), typeof(ILemonRender), typeof(LemonSKElement),
            new PropertyMetadata(null, RenderChanged));

    private static void RenderChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is not LemonSKElement element) return;

        if (e.OldValue is ILemonRender oldRender)
        {
            oldRender.RefreshRequested -= element.OnRenderRefreshRequested;
        }

        if (e.NewValue is ILemonRender newRender)
        {
            newRender.RefreshRequested += element.OnRenderRefreshRequested;
            element.ApplyContentSize();
            element.InvalidateVisual();
        }
    }

    private void OnRenderRefreshRequested(object? sender, EventArgs e)
    {
        ApplyContentSize();
        InvalidateVisual();
    }

    private void ApplyContentSize()
    {
        if (Render == null) return;

        var w = Math.Max(400, Render.CanvasWidth);
        var h = Math.Max(300, Render.CanvasHeight);
        Width = w;
        Height = h;
        MinWidth = w;
        MinHeight = h;
    }
}
