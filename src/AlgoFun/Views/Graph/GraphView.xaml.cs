using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.Graph;
using SkiaSharp;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace AlgoFun.Views.Graph;

[NavigationRegister(Constants.GraphTraversal, Constants.MainRegion, typeof(UserControl),
    Constants.GraphTraversalIcon, DisplayOrder = 36)]
public partial class GraphView : UserControl
{
    public GraphView()
    {
        InitializeComponent();
    }

    private GraphViewModel? ViewModel => DataContext as GraphViewModel;

    private void GraphSKElement_MouseMove(object sender, MouseEventArgs e)
    {
        if (ViewModel == null)
        {
            return;
        }

        var cur = e.GetPosition(sender as IInputElement);
        ViewModel.Height = (int)graphSKElement.ActualHeight;
        ViewModel.Width = (int)graphSKElement.ActualWidth;
        ViewModel.MouseMoveCommand.Execute(new SKPoint((float)cur.X, (float)cur.Y));
    }

    private void graphSKElement_SizeChanged(object sender, SizeChangedEventArgs e)
    {
        if (ViewModel == null)
        {
            return;
        }

        ViewModel.Height = (int)e.NewSize.Height;
        ViewModel.Width = (int)e.NewSize.Width;
    }

    private void graphSKElement_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
    {
        if (ViewModel == null)
        {
            return;
        }

        var cur = e.GetPosition(sender as IInputElement);
        ViewModel.MouseLeftButtonDownCommand.Execute(new SKPoint((float)cur.X, (float)cur.Y));
    }

    private void graphSKElement_MouseLeftButtonUp(object sender, MouseButtonEventArgs e)
    {
        if (ViewModel == null)
        {
            return;
        }

        var cur = e.GetPosition(sender as IInputElement);
        ViewModel.MouseLeftButtonUpCommand.Execute(new SKPoint((float)cur.X, (float)cur.Y));
    }

    private void graphSKElement_MouseRightButtonDown(object sender, MouseButtonEventArgs e)
    {
        if (ViewModel == null)
        {
            return;
        }

        var cur = e.GetPosition(sender as IInputElement);
        ViewModel.MouseRightButtonDownCommand.Execute(new SKPoint((float)cur.X, (float)cur.Y));
    }

    private void graphSKElement_MouseWheel(object sender, MouseWheelEventArgs e)
    {
        if (ViewModel == null)
        {
            return;
        }

        var cur = e.GetPosition(sender as IInputElement);
        ViewModel.MouseWheelCommand.Execute(new SKPoint((float)cur.X, (float)cur.Y));
    }
}
