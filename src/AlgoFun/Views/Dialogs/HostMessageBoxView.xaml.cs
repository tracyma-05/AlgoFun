using AlgoFun.Infrastructures.Attributes;
using System.Windows.Controls;

namespace AlgoFun.Views.Dialogs
{
    [KeyedService(nameof(HostMessageBoxView), typeof(UserControl))]
    public partial class HostMessageBoxView : UserControl
    {
        public HostMessageBoxView()
        {
            InitializeComponent();
        }
    }
}