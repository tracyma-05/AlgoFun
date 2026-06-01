using AlgoFun.Games.MineSweepers.Data;
using AlgoFun.Helpers;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using SkiaSharp;
using System.ComponentModel.DataAnnotations;
using System.Windows;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels.Games;

public partial class MineSweeperViewModel : ObservableValidator, ITransientDependency
{
    private const int BlockSide = 32;
    private MineSweeperData _mineSweeperData = null!;

    public MineSweeperViewModel()
    {
        Count = 15;
        MineCount = 20;
        Delay = 5;
        GenerateMine();
    }

    [ObservableProperty]
    private ImageSource? _imageSource;

    [ObservableProperty]
    [Range(0, int.MaxValue)]
    private int _delay;

    [ObservableProperty]
    [Range(1, int.MaxValue)]
    private int _mineCount;

    [ObservableProperty]
    [Range(5, 40)]
    private int _count;

    [ObservableProperty]
    private int _width;

    [ObservableProperty]
    private int _height;

    [ObservableProperty]
    private string _statusText = "左键翻开，右键插旗。点击「重新开始」可再来一局。";

    [ObservableProperty]
    private int _remainingMines;

    partial void OnCountChanged(int oldValue, int newValue)
    {
        if (newValue < 5)
        {
            Count = 5;
            return;
        }

        if (newValue > 40)
        {
            Count = 40;
            return;
        }

        if (oldValue != newValue)
        {
            GenerateMine();
        }
    }

    partial void OnMineCountChanged(int oldValue, int newValue)
    {
        if (newValue < 1)
        {
            MineCount = 1;
            return;
        }

        var maxMines = Count * Count - 1;
        if (newValue >= maxMines)
        {
            MineCount = maxMines;
            return;
        }

        if (oldValue != newValue)
        {
            GenerateMine();
        }
    }

    [RelayCommand]
    private async Task Open(MouseButtonEventArgs? e)
    {
        if (e?.Source is not System.Windows.Controls.Image image)
        {
            return;
        }

        if (!TryGetCell(image, e, out var row, out var col))
        {
            return;
        }

        if (e.ChangedButton == MouseButton.Left)
        {
            _mineSweeperData.TryOpen(row, col);
        }
        else if (e.ChangedButton == MouseButton.Right)
        {
            _mineSweeperData.TryToggleFlag(row, col);
        }
        else
        {
            return;
        }

        UpdateStatus();
        Render();

        if (Delay > 0)
        {
            await Task.Delay(Delay);
        }
    }

    [RelayCommand]
    private void ReStart() => GenerateMine();

    private void GenerateMine()
    {
        Width = Height = BlockSide * Count;
        _mineSweeperData = new MineSweeperData(Count, Count, MineCount);
        UpdateStatus();
        Render();
    }

    private void UpdateStatus()
    {
        RemainingMines = _mineSweeperData.RemainingMines(MineCount);
        StatusText = _mineSweeperData.State switch
        {
            MineSweeperGameState.Won => "恭喜，全部安全格已翻开！点击「重新开始」再来一局。",
            MineSweeperGameState.Lost => "踩到地雷，游戏结束。点击「重新开始」再来一局。",
            _ => "左键翻开，右键插旗。"
        };
    }

    private bool TryGetCell(System.Windows.Controls.Image image, MouseButtonEventArgs e, out int row, out int col)
    {
        row = 0;
        col = 0;

        if (image.ActualWidth <= 0 || image.ActualHeight <= 0)
        {
            return false;
        }

        var cellWidth = image.ActualWidth / _mineSweeperData.Width;
        var cellHeight = image.ActualHeight / _mineSweeperData.Height;
        col = (int)(e.GetPosition(image).X / cellWidth);
        row = (int)(e.GetPosition(image).Y / cellHeight);

        return _mineSweeperData.InArea(row, col);
    }

    private void Render()
    {
        var writeableBitmap = new WriteableBitmap(Width, Height, 96, 96, PixelFormats.Bgra32, null);
        var bitmapWidth = (int)writeableBitmap.Width;
        var bitmapHeight = (int)writeableBitmap.Height;

        writeableBitmap.Lock();
        var imageInfo = new SKImageInfo
        {
            Width = bitmapWidth,
            Height = bitmapHeight,
            AlphaType = SKAlphaType.Opaque,
            ColorType = SKColorType.Bgra8888,
            ColorSpace = SKColorSpace.CreateSrgb()
        };

        using var surface = SKSurface.Create(imageInfo, writeableBitmap.BackBuffer, bitmapWidth * 4);
        var canvas = surface.Canvas;

        for (var row = 0; row < _mineSweeperData.Width; row++)
        {
            for (var col = 0; col < _mineSweeperData.Height; col++)
            {
                var x = col * BlockSide;
                var y = row * BlockSide;

                if (_mineSweeperData.Opens[row, col])
                {
                    if (_mineSweeperData.IsMine(row, col))
                    {
                        canvas.PutImage(x, y, MineSweeperData.MineImageUrl);
                    }
                    else
                    {
                        var number = _mineSweeperData.GetNumber(row, col);
                        canvas.PutImage(x, y, MineSweeperData.NumberImageUrl(number));
                    }
                }
                else if (_mineSweeperData.Flags[row, col])
                {
                    canvas.PutImage(x, y, MineSweeperData.FlagImageUrl);
                }
                else
                {
                    canvas.PutImage(x, y, MineSweeperData.BlockImageUrl);
                }
            }
        }

        writeableBitmap.AddDirtyRect(new Int32Rect(0, 0, bitmapWidth, bitmapHeight));
        writeableBitmap.Unlock();

        ImageSource = writeableBitmap;
    }
}
