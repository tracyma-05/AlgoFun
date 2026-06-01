using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using System.Windows.Controls;

namespace AlgoFun.Views.Games;

[NavigationRegister(Constants.GamesMineSweeper, Constants.MainRegion, typeof(UserControl), Constants.GamesMineSweeperIcon,
    DisplayOrder = 3)]
public partial class MineSweeperView : UserControl
{
    public MineSweeperView()
    {
        InitializeComponent();
    }
}
