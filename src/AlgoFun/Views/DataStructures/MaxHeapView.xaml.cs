using AlgoFun.Commons;
using AlgoFun.DataStructures.DataRenders;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.DataStructures;
using Microsoft.Extensions.DependencyInjection;
using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Views.DataStructures;

[NavigationRegister(Constants.DataStructureMaxHeap, Constants.MainRegion, typeof(UserControl),
    Constants.DataStructureMaxHeapIcon, DisplayOrder = 25)]
public partial class MaxHeapView : UserControl
{
    public MaxHeapView()
    {
        InitializeComponent();
    }

    private void Page_Loaded(object sender, RoutedEventArgs e)
    {
        if (DataContext is MaxHeapViewModel context
            && context.Render is MaxHeapRender render
            && render.GetHeapArray().Count > 0)
        {
            context.Input = string.Join(',', render.GetHeapArray());
        }
    }
}
