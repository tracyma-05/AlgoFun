using AlgoFun.DataStructures;
using AlgoFun.DataStructures.DataRenders;
using AlgoFun.DataStructures.Messages;
using AlgoFun.Renders;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using CommunityToolkit.Mvvm.Messaging;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels.DataStructures;

public partial class TrieTreeViewModel : ObservableObject, ITransientDependency, IRecipient<RenderMessage>
{
    public TrieTreeViewModel(TrieTreeRender render)
    {
        WeakReferenceMessenger.Default.Register(this);
        Delay = 800;
        Render = render;
        Render.Delay = Delay;
        Render.IsDebug = IsDebug;
    }

    public TrieTreeRender TrieRender => (TrieTreeRender)Render;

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
    private void ShowGuide() => DataStructureGuides.ShowGuideWindow("TrieTree");

    [RelayCommand]
    private async Task Add()
    {
        var word = KeyText.Trim();
        if (string.IsNullOrWhiteSpace(word))
        {
            Response = "请输入单词或数字。";
            return;
        }

        Response = "插入步骤：" + Environment.NewLine;
        await TrieRender.AddWordAsync(word);
        UpdateInput();
    }

    [RelayCommand]
    private async Task Remove()
    {
        var word = KeyText.Trim();
        if (string.IsNullOrWhiteSpace(word))
        {
            Response = "请输入单词或数字。";
            return;
        }

        Response = "删除步骤：" + Environment.NewLine;
        await TrieRender.RemoveWordAsync(word);
        UpdateInput();
    }

    [RelayCommand]
    private async Task Find()
    {
        var word = KeyText.Trim();
        if (string.IsNullOrWhiteSpace(word))
        {
            Response = "请输入单词或数字。";
            return;
        }

        Response = "查找步骤：" + Environment.NewLine;
        var result = await TrieRender.ContainsWord(word);
        Response += $"\"{word}\" {(result ? "存在" : "不存在")}{Environment.NewLine}";
    }

    [RelayCommand]
    private void Load()
    {
        if (string.IsNullOrWhiteSpace(Input)) return;
        Response = string.Empty;
        TrieRender.InputWordsBuffer = Input.Split(',', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries)
            .ToList();
        Render.ReInit = true;
    }

    public void Receive(RenderMessage message)
    {
        if (message.Type == RenderType.TrieTree)
        {
            Response += message.Message + Environment.NewLine;
        }
    }

    private void UpdateInput()
    {
        if (TrieRender.Words.Any())
        {
            Input = string.Join(',', TrieRender.Words.OrderBy(x => x, StringComparer.Ordinal));
        }
    }
}
