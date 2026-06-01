using System.IO;
using Hangfire;
using Hangfire.Storage.SQLite;
using AlgoFun.Infrastructures;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Infrastructures.Data;
using AlgoFun.Services.Hangfire;
using AlgoFun.Services.Theming;
using Microsoft.Extensions.Configuration;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.Extensions.Options;
using System.Windows;
using Volo.Abp;
using Volo.Abp.Autofac;
using Volo.Abp.BackgroundJobs.Hangfire;
using Volo.Abp.Hangfire;
using Volo.Abp.Modularity;

namespace AlgoFun;

[DependsOn(
    typeof(AbpAutofacModule),
    typeof(AbpBackgroundJobsHangfireModule))]
public class WpfModule : AbpModule
{
    public override void ConfigureServices(ServiceConfigurationContext context)
    {
        var configuration = new ConfigurationBuilder()
            .SetBasePath(AppDomain.CurrentDomain.BaseDirectory)
            .AddJsonFile("appsettings.json", optional: true, reloadOnChange: true)
            .Build();
        context.Services.AddSingleton<IConfiguration>(configuration);

        context.Services.AddSingleton<JobStorage>(sp =>
        {
            var configuration = sp.GetRequiredService<IConfiguration>();
            var databasePath = AppSqlitePaths.ResolveDatabaseFile(configuration);
            var directory = Path.GetDirectoryName(databasePath);
            if (!string.IsNullOrEmpty(directory))
                Directory.CreateDirectory(directory);

            return new SQLiteStorage(databasePath);
        });
        context.Services.AddSingleton<IConfigureOptions<AbpHangfireOptions>, ConfigureAbpHangfireJobStorage>();
        context.Services.AddSingleton<HangfireLocalDashboardHost>();

        context.Services.AddSingleton<IAppThemePreferencesStore, AppThemePreferencesSqliteStore>();
        context.Services.AddSingleton<IAppThemeService, AppThemeService>();

        context.Services.AddTransient<ViewModels.Tools.CronHangfireViewModel>();
        context.Services.AddTransient<ViewModels.Games.MazeViewModel>();
        context.Services.AddTransient<ViewModels.Games.MineSweeperViewModel>();
        context.Services.AddTransient<ViewModels.Games.PuzzleViewModel>();
        context.Services.AddTransient<ViewModels.FractalDrawing.FractalDrawingViewModel>();
        context.Services.AddTransient<ViewModels.Graph.GraphViewModel>();
        context.Services.AddTransient<ViewModels.Algo.SortVisualizationViewModel>();
        context.Services.AddTransient<ViewModels.DataStructures.AVLTreeViewModel>();
        context.Services.AddTransient<ViewModels.DataStructures.RBTreeViewModel>();
        context.Services.AddTransient<ViewModels.DataStructures.SkipListViewModel>();
        context.Services.AddTransient<ViewModels.DataStructures.MaxHeapViewModel>();
        context.Services.AddTransient<ViewModels.DataStructures.BSTreeViewModel>();
        context.Services.AddTransient<ViewModels.DataStructures.TwoThreeTreeViewModel>();
        context.Services.AddTransient<ViewModels.DataStructures.BPlusTreeViewModel>();
        context.Services.AddTransient<ViewModels.DataStructures.TrieTreeViewModel>();
        context.Services.AddTransient<ViewModels.DataStructures.BTreeViewModel>();
        context.Services.AddTransient<ViewModels.DataStructures.SplayTreeViewModel>();

        context.Services.AddKeyedServicesFromAssembly(typeof(WpfModule).Assembly);
        context.Services.AddNavigationServiceFromAssembly(typeof(WpfModule).Assembly);

        EventManager.RegisterClassHandler(typeof(FrameworkElement), FrameworkElement.LoadedEvent, new RoutedEventHandler((s, _) =>
        {
            if (s is FrameworkElement view)
            {
                ViewModelLocator.AutoWireViewModel(view, App.ServiceProvider);
            }
        }));
    }

    public override void OnApplicationInitialization(ApplicationInitializationContext context)
    {
        var storage = context.ServiceProvider.GetRequiredService<JobStorage>();
        JobStorage.Current = storage;

        RecurringJob.AddOrUpdate(
            "sample-heartbeat",
            () => SampleCronJobs.WriteHeartbeat(),
            Cron.Hourly);

        var dashboard = context.ServiceProvider.GetRequiredService<HangfireLocalDashboardHost>();
        dashboard.StartAsync(CancellationToken.None).GetAwaiter().GetResult();
    }

    public override void OnApplicationShutdown(ApplicationShutdownContext context)
    {
        var dashboard = context.ServiceProvider.GetService<HangfireLocalDashboardHost>();
        dashboard?.DisposeAsync().GetAwaiter().GetResult();
    }
}
