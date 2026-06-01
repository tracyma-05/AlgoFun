using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using AlgoFun.Infrastructures.Dialogs;
using AlgoFun.Infrastructures.Navigations;

namespace AlgoFun.Models
{
    public partial class NavigationViewModel : ObservableObject, INavigationAware
    {
        [ObservableProperty]
        private string _title;

        public IHostDialogService HostDialogService { get; private set; }

        public NavigationViewModel(IHostDialogService hostDialogService)
        {
            HostDialogService = hostDialogService;
        }

        [RelayCommand]
        public virtual void Refresh() { }

        public virtual void OnNavigatedFrom(NavigationContext navigationContext) { }

        public virtual void OnNavigatedTo(NavigationContext navigationContext) { }
    }
}
