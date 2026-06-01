using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.DataStructures;
using Microsoft.Extensions.DependencyInjection;
using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Views.DataStructures;

[NavigationRegister(Constants.DataStructureAvlTree, Constants.MainRegion, typeof(UserControl),
    Constants.DataStructureAvlTreeIcon, DisplayOrder = 27)]
public partial class AVLTreeView : UserControl
{
    public AVLTreeView()
    {
        InitializeComponent();
    }

    private void Page_Loaded(object sender, RoutedEventArgs e)
    {
        if (DataContext is AVLTreeViewModel context && context.Render.Keys.Any())
        {
            context.Input = string.Join(',', context.Render.Keys);
        }
    }
}
