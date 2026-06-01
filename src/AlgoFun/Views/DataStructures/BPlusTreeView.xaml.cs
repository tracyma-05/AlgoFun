using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.DataStructures;
using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Views.DataStructures;

[NavigationRegister(Constants.DataStructureBPlusTree, Constants.MainRegion, typeof(UserControl),
    Constants.DataStructureBPlusTreeIcon, DisplayOrder = 31)]
public partial class BPlusTreeView : UserControl
{
    public BPlusTreeView() => InitializeComponent();

    private void Page_Loaded(object sender, RoutedEventArgs e)
    {
        if (DataContext is BPlusTreeViewModel context && context.Render.Keys.Any())
        {
            context.Input = string.Join(',', context.Render.Keys.OrderBy(x => x));
        }
    }
}
