using AlgoFun.Graph.Renders;
using SkiaSharp.Views.WPF;
using System.Windows;

namespace AlgoFun.Graph.Controls;

public class GraphSKElement : SKElement
{
    protected override void OnPaintSurface(SkiaSharp.Views.Desktop.SKPaintSurfaceEventArgs e)
    {
        if (GraphRender == null)
        {
            return;
        }

        GraphRender.PaintSurface(e.Surface, e.Info);
    }

    public IGraphRender GraphRender
    {
        get => (IGraphRender)GetValue(GraphRenderProperty);
        set => SetValue(GraphRenderProperty, value);
    }

    public static readonly DependencyProperty GraphRenderProperty =
        DependencyProperty.Register(nameof(GraphRender), typeof(IGraphRender), typeof(GraphSKElement),
            new PropertyMetadata(null, RenderChanged));

    private static GraphSKElement? sKRenderView;

    private static void RenderChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is GraphSKElement element)
        {
            sKRenderView = element;
        }

        if (e.OldValue is IGraphRender oldValue)
        {
            oldValue.RefreshRequested -= Renderer_RefreshRequested;
        }

        if (e.NewValue is IGraphRender newValue)
        {
            newValue.RefreshRequested += Renderer_RefreshRequested;
        }
    }

    private static void Renderer_RefreshRequested(object? sender, EventArgs e)
    {
        sKRenderView?.InvalidateVisual();
    }
}
