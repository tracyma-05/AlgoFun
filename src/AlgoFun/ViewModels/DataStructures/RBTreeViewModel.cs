using AlgoFun.DataStructures;
using AlgoFun.DataStructures.DataRenders;
using AlgoFun.DataStructures.Messages;
using AlgoFun.Renders;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using CommunityToolkit.Mvvm.Messaging;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels.DataStructures
{
    [ObservableObject]
    public partial class RBTreeViewModel : ITransientDependency, IRecipient<RenderMessage>
    {
        public RBTreeViewModel(RBTreeRender render)
        {
            WeakReferenceMessenger.Default.Register(this);

            Delay = 1000;
            Render = render;
            Render.Delay = Delay;
            Render.IsDebug = IsDebug;
        }

        [ObservableProperty]
        private ILemonRender _render;

        [ObservableProperty]
        private int _delay;

        partial void OnDelayChanged(int oldValue, int newValue)
        {
            if (Render != null) Render.Delay = Delay;
        }

        [ObservableProperty]
        private bool _isDebug;

        [ObservableProperty]
        private string _keyText = string.Empty;

        [ObservableProperty]
        private string _input;

        [ObservableProperty]
        private string _response;

        partial void OnIsDebugChanged(bool oldValue, bool newValue)
        {
            Render.IsDebug = IsDebug;
        }

        [RelayCommand]
        private void ShowGuide() => DataStructureGuides.ShowGuideWindow("RBTree");

        [RelayCommand]
        private async Task Add(CancellationToken token)
        {
            if (!DataStructureViewModelHelper.TryParseKey(KeyText, out var key))
            {
                Response = "请输入有效的整数 Key。";
                return;
            }

            Response = $"Add Step:{Environment.NewLine}";
            await Render.AddAsync(key);
            if (!Render.Keys.Contains(key))
            {
                Render.Keys.Add(key);
            }

            UpdateInput();
        }

        [RelayCommand]
        private async Task Remove(CancellationToken token)
        {
            if (!DataStructureViewModelHelper.TryParseKey(KeyText, out var key))
            {
                Response = "请输入有效的整数 Key。";
                return;
            }

            Response = $"Remove Step:{Environment.NewLine}";
            await Render.RemoveAsync(key);
            Render.Keys.Remove(key);
            UpdateInput();
        }

        [RelayCommand]
        private async Task Find(CancellationToken token)
        {
            if (!DataStructureViewModelHelper.TryParseKey(KeyText, out var key))
            {
                Response = "请输入有效的整数 Key。";
                return;
            }

            Response = $"Find Step:{Environment.NewLine}";
            var result = await Render.Contains(key);
            Response += $"Is {key} exist: {result.ToString()}{Environment.NewLine}";
        }

        [RelayCommand]
        private void Load()
        {
            if (string.IsNullOrEmpty(Input)) return;
            Response = string.Empty;
            var numbers = Input.Split(',').Select(int.Parse).ToList();
            Render.Keys = numbers;
            Render.ReInit = true;
        }

        [RelayCommand]
        private async Task LR(CancellationToken token)
        {
            Input = "8";
            LoadCommand.Execute(null);

            IsDebug = true;
            KeyText = "9";
            await AddCommand.ExecuteAsync(null);

            KeyText = "10";
            await AddCommand.ExecuteAsync(null);

            KeyText = "11";
            await AddCommand.ExecuteAsync(null);
            Input = "8,9,10,11";
            IsDebug = false;
        }

        [RelayCommand]
        private async Task RR(CancellationToken token)
        {
            Input = "10";
            LoadCommand.Execute(null);

            IsDebug = true;
            KeyText = "9";
            await AddCommand.ExecuteAsync(null);

            KeyText = "8";
            await AddCommand.ExecuteAsync(null);
            Input = "10,9,8";
            IsDebug = false;
        }

        [RelayCommand]
        private async Task FC(CancellationToken token)
        {
            Input = "8";
            LoadCommand.Execute(null);

            IsDebug = true;
            KeyText = "9";
            await AddCommand.ExecuteAsync(null);

            KeyText = "10";
            await AddCommand.ExecuteAsync(null);
            Input = "8,9,10";
            IsDebug = false;
        }

        #region private

        private void UpdateInput()
        {
            if (Render.Keys.Any())
            {
                Input = string.Join(',', Render.Keys);
            }
        }

        public void Receive(RenderMessage message)
        {
            if (message.Type == RenderType.RBTree)
            {
                Response += $"{message.Message}{Environment.NewLine}";
            }
        }

        #endregion
    }
}