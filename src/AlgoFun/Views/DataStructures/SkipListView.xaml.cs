using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.DataStructures;
using Microsoft.Extensions.DependencyInjection;
using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Views.DataStructures;

[NavigationRegister(Constants.DataStructureSkipList, Constants.MainRegion, typeof(UserControl),
    Constants.DataStructureSkipListIcon, DisplayOrder = 29)]
public partial class SkipListView : UserControl
{
    public SkipListView()
    {
        InitializeComponent();
    }

    private void Page_Loaded(object sender, RoutedEventArgs e)
    {
        if (DataContext is SkipListViewModel context && context.Render.Keys.Any())
        {
            context.Input = string.Join(',', context.Render.Keys);
        }
    }
}
