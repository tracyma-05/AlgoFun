using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using AlgoFun.Commons;
using AlgoFun.Infrastructures.Navigations;
using AlgoFun.Models;
using AlgoFun.Services.Theming;
using System.Collections.ObjectModel;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels
{
    [ObservableObject]
    public partial class MainWindowViewModel : ISingletonDependency
    {
        private readonly INavigationService _navigationService;
        private readonly IAppThemeService _appThemeService;
        private bool _muteIsDarkThemeCallback;

        public MainWindowViewModel(INavigationService navigationService, IAppThemeService appThemeService)
        {
            _navigationService = navigationService;
            _appThemeService = appThemeService;
            _appThemeService.DarkThemeChanged += OnAppDarkThemeChanged;

            NavigationItems = Constants.NavigationItems;

            IsDarkTheme = _appThemeService.IsDarkTheme();
            var defaultMenu = Constants.NavigationItems
                .FirstOrDefault(x => x.Title == "Settings")?
                .Items.FirstOrDefault(x => x.Title == "Theme");
            defaultMenu?.IsSelected = true;
            if (!string.IsNullOrEmpty(defaultMenu?.Title))
                navigationService.Navigate(defaultMenu.Title);
        }

        [ObservableProperty]
        private ObservableCollection<NavigationItem> _navigationItems;

        [ObservableProperty]
        private bool _isDarkTheme;

        partial void OnIsDarkThemeChanged(bool value)
        {
            if (_muteIsDarkThemeCallback)
            {
                return;
            }

            _appThemeService.SetDarkTheme(value);
        }

        private void OnAppDarkThemeChanged(object? sender, bool isDark)
        {
            if (IsDarkTheme == isDark)
            {
                return;
            }

            _muteIsDarkThemeCallback = true;
            try
            {
                IsDarkTheme = isDark;
            }
            finally
            {
                _muteIsDarkThemeCallback = false;
            }
        }

        [RelayCommand]
        private void Navigate(NavigationItem item)
        {
            var route = string.IsNullOrWhiteSpace(item.RouteName) ? item.Title : item.RouteName;
            _navigationService.Navigate(route);
        }
    }
}
