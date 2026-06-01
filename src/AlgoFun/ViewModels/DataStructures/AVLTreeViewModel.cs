using AlgoFun.DataStructures;
using AlgoFun.DataStructures.DataRenders;
using AlgoFun.DataStructures.Messages;
using AlgoFun.Renders;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using CommunityToolkit.Mvvm.Messaging;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels.DataStructures;

public partial class AVLTreeViewModel : ObservableObject, ITransientDependency, IRecipient<RenderMessage>
{
    public AVLTreeViewModel(AVLTreeRender render)
    {
        WeakReferenceMessenger.Default.Register(this);
        Render = render;
        Delay = 800;
        render.Delay = Delay;
        render.IsDebug = IsDebug;
    }

    private AVLTreeRender AvlRender => (AVLTreeRender)Render;

    [ObservableProperty]
    private ILemonRender _render;

    [ObservableProperty]
    private int _delay;

    partial void OnDelayChanged(int value)
    {
        Render.Delay = value;
        AvlRender.Delay = value;
    }

    [ObservableProperty]
    private bool _isDebug;

    partial void OnIsDebugChanged(bool value)
    {
        Render.IsDebug = value;
        AvlRender.IsDebug = value;
    }

    [ObservableProperty]
    private string _keyText = string.Empty;

    [ObservableProperty]
    private string _input = string.Empty;

    [ObservableProperty]
    private string _response = string.Empty;

    [RelayCommand]
    private void ShowGuide() => DataStructureGuides.ShowGuideWindow("AVLTree");

    [RelayCommand]
    private async Task Add()
    {
        if (!DataStructureViewModelHelper.TryParseKey(KeyText, out var key))
        {
            Response = "请输入有效的整数 Key。";
            return;
        }

        Response = "插入步骤：" + Environment.NewLine;
        await Render.AddAsync(key);
        UpdateInput();
    }

    [RelayCommand]
    private async Task Remove()
    {
        if (!DataStructureViewModelHelper.TryParseKey(KeyText, out var key))
        {
            Response = "请输入有效的整数 Key。";
            return;
        }

        Response = "删除步骤：" + Environment.NewLine;
        await Render.RemoveAsync(key);
        UpdateInput();
    }

    [RelayCommand]
    private async Task Find()
    {
        if (!DataStructureViewModelHelper.TryParseKey(KeyText, out var key))
        {
            Response = "请输入有效的整数 Key。";
            return;
        }

        Response = "查找步骤：" + Environment.NewLine;
        var result = await Render.Contains(key);
        Response += $"键 {key} {(result ? "存在" : "不存在")}{Environment.NewLine}";
    }

    [RelayCommand]
    private async Task Load()
    {
        if (string.IsNullOrWhiteSpace(Input)) return;
        Response = string.Empty;
        var numbers = ParseInput();
        await AvlRender.RebuildAsync(numbers);
        UpdateInput();
    }

    [RelayCommand]
    private async Task LL() => await RunRotationDemoAsync(
        "LL（右旋）演示",
        [10],
        [9, 8]);

    [RelayCommand]
    private async Task RR() => await RunRotationDemoAsync(
        "RR（左旋）演示",
        [8],
        [9, 10]);

    [RelayCommand]
    private async Task LR() => await RunRotationDemoAsync(
        "LR 演示",
        [15],
        [9, 10]);

    [RelayCommand]
    private async Task RL() => await RunRotationDemoAsync(
        "RL 演示",
        [10],
        [15, 11]);

    private async Task RunRotationDemoAsync(string title, int[] initial, int[] additions)
    {
        Response = title + "：" + Environment.NewLine;
        var wasDebug = IsDebug;
        IsDebug = true;
        AvlRender.Delay = Delay;
        try
        {
            await AvlRender.RebuildAsync(initial);
            foreach (var value in additions)
            {
                KeyText = value.ToString();
                await Render.AddAsync(value);
            }

            UpdateInput();
        }
        finally
        {
            IsDebug = wasDebug;
            AvlRender.IsDebug = wasDebug;
        }
    }

    private List<int> ParseInput() =>
        Input.Split(',', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries)
            .Select(int.Parse)
            .ToList();

    private void UpdateInput()
    {
        if (Render.Keys.Any())
        {
            Input = string.Join(',', Render.Keys);
        }
    }

    public void Receive(RenderMessage message)
    {
        if (message.Type == RenderType.AVLTree)
        {
            Response += message.Message + Environment.NewLine;
        }
    }
}
