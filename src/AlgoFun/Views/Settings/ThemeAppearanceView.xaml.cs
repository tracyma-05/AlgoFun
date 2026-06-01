using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using Microsoft.Extensions.DependencyInjection;
using System.Windows.Controls;

namespace AlgoFun.Views.Settings;

[NavigationRegister(Constants.ThemeAppearance, Constants.MainRegion, typeof(UserControl), Constants.ThemeAppearanceIcon,
    ServiceLifetime.Singleton, DisplayOrder = 5)]
public partial class ThemeAppearanceView : UserControl
{
    public ThemeAppearanceView()
    {
        InitializeComponent();
    }
}
