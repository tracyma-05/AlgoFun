using CommunityToolkit.Mvvm.ComponentModel;
using AlgoFun.Infrastructures.Dialogs;
using AlgoFun.Models;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels.Dialogs
{
    [ObservableObject]
    public partial class HostMessageBoxViewModel : HostDialogViewModel, ITransientDependency
    {
        [ObservableProperty]
        private string _message;

        [ObservableProperty]
        private string _title;

        public HostMessageBoxViewModel(IHostDialogService dialogService)
            : base(dialogService)
        {
        }

        public override void OnDialogOpened(IDialogParameters parameters)
        {
            if (parameters.ContainsKey("Title"))
                Title = parameters.GetValue<string>("Title");

            if (parameters.ContainsKey("Message"))
                Message = parameters.GetValue<string>("Message");
        }
    }
}
