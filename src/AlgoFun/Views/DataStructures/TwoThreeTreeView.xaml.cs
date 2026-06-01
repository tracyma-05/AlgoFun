using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.DataStructures;
using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Views.DataStructures;

[NavigationRegister(Constants.DataStructureTwoThreeTree, Constants.MainRegion, typeof(UserControl),
    Constants.DataStructureTwoThreeTreeIcon, DisplayOrder = 30)]
public partial class TwoThreeTreeView : UserControl
{
    public TwoThreeTreeView() => InitializeComponent();

    private void Page_Loaded(object sender, RoutedEventArgs e)
    {
        if (DataContext is TwoThreeTreeViewModel context && context.Render.Keys.Any())
        {
            context.Input = string.Join(',', context.Render.Keys.OrderBy(x => x));
        }
    }
}
