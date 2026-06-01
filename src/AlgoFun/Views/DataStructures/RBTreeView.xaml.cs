using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.DataStructures;
using Microsoft.Extensions.DependencyInjection;
using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Views.DataStructures;

[NavigationRegister(Constants.DataStructureRbTree, Constants.MainRegion, typeof(UserControl),
    Constants.DataStructureRbTreeIcon, DisplayOrder = 28)]
public partial class RBTreeView : UserControl
{
    public RBTreeView()
    {
        InitializeComponent();
    }

    private void Page_Loaded(object sender, RoutedEventArgs e)
    {
        if (DataContext is RBTreeViewModel context && context.Render.Keys.Any())
        {
            context.Input = string.Join(',', context.Render.Keys);
        }
    }
}
