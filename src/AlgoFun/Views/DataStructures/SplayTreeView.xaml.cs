using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.DataStructures;
using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Views.DataStructures;

[NavigationRegister(Constants.DataStructureSplayTree, Constants.MainRegion, typeof(UserControl),
    Constants.DataStructureSplayTreeIcon, DisplayOrder = 34)]
public partial class SplayTreeView : UserControl
{
    public SplayTreeView() => InitializeComponent();

    private void Page_Loaded(object sender, RoutedEventArgs e)
    {
        if (DataContext is SplayTreeViewModel context && context.Render.Keys.Any())
        {
            context.Input = string.Join(',', context.Render.Keys.OrderBy(x => x));
        }
    }
}
