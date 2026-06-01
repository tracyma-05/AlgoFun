using AlgoFun.DataStructures;
using AlgoFun.DataStructures.DataRenders;
using AlgoFun.DataStructures.Messages;
using AlgoFun.Renders;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using CommunityToolkit.Mvvm.Messaging;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels.DataStructures;

public partial class MaxHeapViewModel : ObservableObject, ITransientDependency, IRecipient<RenderMessage>
{
    public MaxHeapViewModel(MaxHeapRender render)
    {
        WeakReferenceMessenger.Default.Register(this);
        Delay = 800;
        Render = render;
        Render.Delay = Delay;
        Render.IsDebug = IsDebug;
    }

    [ObservableProperty]
    private ILemonRender _render = null!;

    [ObservableProperty]
    private int _delay;

    partial void OnDelayChanged(int value)
    {
        if (Render != null) Render.Delay = value;
    }

    [ObservableProperty]
    private bool _isDebug;

    partial void OnIsDebugChanged(bool value)
    {
        if (Render != null) Render.IsDebug = value;
    }

    [ObservableProperty]
    private string _keyText = string.Empty;

    [ObservableProperty]
    private string _input = string.Empty;

    [ObservableProperty]
    private string _response = string.Empty;

    [RelayCommand]
    private void ShowGuide() => DataStructureGuides.ShowGuideWindow("MaxHeap");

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
    private async Task RemoveMax()
    {
        Response = "删除堆顶步骤：" + Environment.NewLine;
        if (Render is MaxHeapRender heapRender)
        {
            await heapRender.ExtractMaxAsync();
        }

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
    private void Load()
    {
        if (string.IsNullOrWhiteSpace(Input)) return;
        Response = string.Empty;
        var numbers = Input.Split(',', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries)
            .Select(int.Parse)
            .ToList();
        Render.Keys = numbers;
        Render.ReInit = true;
    }

    public void Receive(RenderMessage message)
    {
        if (message.Type == RenderType.MaxHeap)
        {
            Response += message.Message + Environment.NewLine;
        }
    }

    private void UpdateInput()
    {
        if (Render is MaxHeapRender heapRender && heapRender.GetHeapArray().Count > 0)
        {
            Input = string.Join(',', heapRender.GetHeapArray());
        }
        else
        {
            Input = string.Empty;
        }
    }
}
