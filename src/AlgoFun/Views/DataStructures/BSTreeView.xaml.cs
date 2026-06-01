using AlgoFun.Commons;
using AlgoFun.DataStructures.DataRenders;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.DataStructures;
using Microsoft.Extensions.DependencyInjection;
using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Views.DataStructures;

[NavigationRegister(Constants.DataStructureBsTree, Constants.MainRegion, typeof(UserControl),
    Constants.DataStructureBsTreeIcon, DisplayOrder = 26)]
public partial class BSTreeView : UserControl
{
    public BSTreeView()
    {
        InitializeComponent();
    }

    private void Page_Loaded(object sender, RoutedEventArgs e)
    {
        if (DataContext is BSTreeViewModel context && context.Render.Keys.Any())
        {
            context.Input = string.Join(',', context.Render.Keys.OrderBy(x => x));
        }
    }
}
