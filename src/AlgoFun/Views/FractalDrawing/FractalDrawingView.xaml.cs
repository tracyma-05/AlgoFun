using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.FractalDrawing;
using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Views.FractalDrawing;

[NavigationRegister(Constants.FractalFractalDrawing, Constants.MainRegion, typeof(UserControl),
    Constants.FractalFractalDrawingIcon, DisplayOrder = 1)]
public partial class FractalDrawingView : UserControl
{
    public FractalDrawingView()
    {
        InitializeComponent();
    }

    private void SKElementRender_SizeChanged(object sender, SizeChangedEventArgs e)
    {
        if (DataContext is not FractalDrawingViewModel context)
        {
            return;
        }

        context.Height = (int)e.NewSize.Height;
        context.Width = (int)e.NewSize.Width;
    }
}
