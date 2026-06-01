using System.Windows;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.Infrastructures.Dialogs
{
    public partial class DialogWindow : Window, IDialogWindow, ISingletonDependency
    {
        public IDialogResult Result { get; set; }

        public DialogWindow()
        {
            InitializeComponent();
        }
    }
}