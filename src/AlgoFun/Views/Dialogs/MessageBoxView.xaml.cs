using AlgoFun.Infrastructures.Attributes;
using System.Windows.Controls;

namespace AlgoFun.Views.Dialogs
{
    [KeyedService(nameof(MessageBoxView), typeof(UserControl))]
    public partial class MessageBoxView : UserControl
    {
        public MessageBoxView()
        {
            InitializeComponent();
        }
    }
}