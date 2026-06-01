using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.DataStructures;
using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Views.DataStructures;

[NavigationRegister(Constants.DataStructureTrieTree, Constants.MainRegion, typeof(UserControl),
    Constants.DataStructureTrieTreeIcon, DisplayOrder = 32)]
public partial class TrieTreeView : UserControl
{
    public TrieTreeView() => InitializeComponent();

    private void Page_Loaded(object sender, RoutedEventArgs e)
    {
        if (DataContext is TrieTreeViewModel context && context.TrieRender.Words.Any())
        {
            context.Input = string.Join(',', context.TrieRender.Words.OrderBy(x => x, StringComparer.Ordinal));
        }
    }
}
