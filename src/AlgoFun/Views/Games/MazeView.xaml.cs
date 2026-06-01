using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using Microsoft.Extensions.DependencyInjection;
using System.Windows.Controls;

namespace AlgoFun.Views.Games;

[NavigationRegister(Constants.GamesMaze, Constants.MainRegion, typeof(UserControl), Constants.GamesMazeIcon,
    DisplayOrder = 2)]
public partial class MazeView : UserControl
{
    public MazeView()
    {
        InitializeComponent();
    }
}
