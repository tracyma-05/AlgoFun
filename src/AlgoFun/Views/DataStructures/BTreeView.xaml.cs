using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.DataStructures;
using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Views.DataStructures;

[NavigationRegister(Constants.DataStructureBTree, Constants.MainRegion, typeof(UserControl),
    Constants.DataStructureBTreeIcon, DisplayOrder = 33)]
public partial class BTreeView : UserControl
{
    public BTreeView() => InitializeComponent();

    private void Page_Loaded(object sender, RoutedEventArgs e)
    {
        if (DataContext is BTreeViewModel context && context.Render.Keys.Any())
        {
            context.Input = string.Join(',', context.Render.Keys.OrderBy(x => x));
        }
    }
}
