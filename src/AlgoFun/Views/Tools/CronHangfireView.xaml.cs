using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using Microsoft.Extensions.DependencyInjection;
using System.Windows.Controls;

namespace AlgoFun.Views.Tools;

[NavigationRegister(Constants.Cron, Constants.MainRegion, typeof(UserControl), Constants.CronIcon, ServiceLifetime.Transient, DisplayOrder = 11)]
public partial class CronHangfireView : UserControl
{
    public CronHangfireView()
    {
        InitializeComponent();
    }
}
