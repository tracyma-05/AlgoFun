using AlgoFun.DataStructures;
using AlgoFun.DataStructures.DataRenders;
using AlgoFun.Renders;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels.DataStructures
{
    [ObservableObject]
    public partial class SkipListViewModel : ITransientDependency
    {
        public SkipListViewModel(SkipListRender render)
        {
            Delay = 1000;
            Render = render;
            Render.Delay = Delay;
        }

        [ObservableProperty]
        private ILemonRender _render;

        [ObservableProperty]
        private int _delay;

        [ObservableProperty]
        private string _keyText = string.Empty;

        [ObservableProperty]
        private string _input;

        [ObservableProperty]
        private string _response;

        [RelayCommand]
        private void ShowGuide() => DataStructureGuides.ShowGuideWindow("SkipList");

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
            var numbers = Input.Split(',').Select(int.Parse).ToList();
            Render.Keys = numbers;
            Render.ReInit = true;
        }

        #region private

        private void UpdateInput()
        {
            if (Render.Keys.Any())
            {
                Input = string.Join(',', Render.Keys);
            }
        }

        #endregion
    }
}