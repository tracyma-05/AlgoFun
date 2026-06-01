using AlgoFun.FractalDrawing.Renders;
using SkiaSharp.Views.WPF;
using System.Windows;

namespace AlgoFun.FractalDrawing.Controls;

public class SKElementRender : SKElement
{
    protected override void OnPaintSurface(SkiaSharp.Views.Desktop.SKPaintSurfaceEventArgs e)
    {
        Render?.PaintSurface(e.Surface, e.Info);
    }

    public INextRender? Render
    {
        get => (INextRender?)GetValue(RenderProperty);
        set => SetValue(RenderProperty, value);
    }

    public static readonly DependencyProperty RenderProperty =
        DependencyProperty.Register(
            nameof(Render),
            typeof(INextRender),
            typeof(SKElementRender),
            new PropertyMetadata(null, OnRenderChanged));

    private static SKElementRender? _skRenderView;

    private static void OnRenderChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is SKElementRender renderView)
        {
            _skRenderView = renderView;
        }

        if (e.OldValue is INextRender oldValue)
        {
            oldValue.RefreshRequested -= OnRendererRefreshRequested;
        }

        if (e.NewValue is INextRender newValue)
        {
            newValue.RefreshRequested += OnRendererRefreshRequested;
        }

        _skRenderView?.InvalidateVisual();
    }

    private static void OnRendererRefreshRequested(object? sender, EventArgs e)
    {
        _skRenderView?.InvalidateVisual();
    }
}
