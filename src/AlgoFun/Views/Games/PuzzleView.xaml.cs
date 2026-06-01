using AlgoFun.Commons;
using AlgoFun.Games.Puzzle.Controls;
using AlgoFun.Games.Puzzle.Models;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.ViewModels.Games;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;

namespace AlgoFun.Views.Games;

[NavigationRegister(Constants.GamesPuzzle, Constants.MainRegion, typeof(UserControl), Constants.GamesPuzzleIcon,
    DisplayOrder = 1)]
public partial class PuzzleView : UserControl
{
    private Point _dragStartPoint;
    private bool _isDragging;

    public PuzzleView()
    {
        InitializeComponent();
    }

    private PuzzleViewModel? ViewModel => DataContext as PuzzleViewModel;

    private void desk_PreviewMouseLeftButtonDown(object sender, MouseButtonEventArgs e)
    {
        _dragStartPoint = e.GetPosition(null);
        _isDragging = false;
    }

    private void desk_PreviewMouseMove(object sender, MouseEventArgs e)
    {
        if (e.LeftButton != MouseButtonState.Pressed || _isDragging)
        {
            return;
        }

        var position = e.GetPosition(null);
        if (Math.Abs(position.X - _dragStartPoint.X) < SystemParameters.MinimumHorizontalDragDistance &&
            Math.Abs(position.Y - _dragStartPoint.Y) < SystemParameters.MinimumVerticalDragDistance)
        {
            return;
        }

        if (e.OriginalSource is not DependencyObject source)
        {
            return;
        }

        var container = FindDataContextAncestor<Desk>(source);
        if (container?.DataContext is not Desk data)
        {
            return;
        }

        _isDragging = true;
        DragDrop.DoDragDrop(container, data, DragDropEffects.Copy);
        _isDragging = false;
        ViewModel?.ClearPlacementPreview();
        mainBoard.RefreshDisplay();
    }

    private void desk_PreviewMouseWheel(object sender, MouseWheelEventArgs e)
    {
        if (FindAncestor<ScrollViewer>((DependencyObject)sender) is ScrollViewer scrollViewer)
        {
            scrollViewer.RaiseEvent(new MouseWheelEventArgs(e.MouseDevice, e.Timestamp, e.Delta)
            {
                RoutedEvent = MouseWheelEvent,
                Source = scrollViewer
            });
        }
    }

    private void MainBoard_DragOver(object sender, DragEventArgs e)
    {
        if (ViewModel == null || sender is not PuzzlePanel puzzle)
        {
            e.Effects = DragDropEffects.None;
            e.Handled = true;
            return;
        }

        if (!e.Data.GetDataPresent(typeof(Desk)))
        {
            ViewModel.ClearPlacementPreview();
            e.Effects = DragDropEffects.None;
            e.Handled = true;
            return;
        }

        var piece = (Desk)e.Data.GetData(typeof(Desk))!;
        var (row, column) = GetCellFromPosition(puzzle, e.GetPosition(puzzle));
        ViewModel.UpdatePlacementPreview(piece, row, column);
        puzzle.RefreshDisplay();

        e.Effects = ViewModel.IsPlacementPreviewValid ? DragDropEffects.Copy : DragDropEffects.None;
        e.Handled = true;
    }

    private void MainBoard_DragLeave(object sender, DragEventArgs e)
    {
        ViewModel?.ClearPlacementPreview();
        if (sender is PuzzlePanel puzzle)
        {
            puzzle.RefreshDisplay();
        }
    }

    private void MainBoard_Drop(object sender, DragEventArgs e)
    {
        if (ViewModel == null || sender is not PuzzlePanel puzzle)
        {
            return;
        }

        if (e.Data.GetData(typeof(Desk)) is not Desk piece)
        {
            ViewModel.ClearPlacementPreview();
            puzzle.RefreshDisplay();
            return;
        }

        var (row, column) = GetCellFromPosition(puzzle, e.GetPosition(puzzle));
        ViewModel.TryCommitDrop(piece, row, column);
        puzzle.RefreshDisplay();
        e.Handled = true;
    }

    private static (int Row, int Column) GetCellFromPosition(PuzzlePanel puzzle, Point position)
    {
        var row = (int)(position.Y / (puzzle.ActualHeight / puzzle.Rows));
        var column = (int)(position.X / (puzzle.ActualWidth / puzzle.Columns));
        row = Math.Clamp(row, 0, puzzle.Rows - 1);
        column = Math.Clamp(column, 0, puzzle.Columns - 1);
        return (row, column);
    }

    private static FrameworkElement? FindDataContextAncestor<T>(DependencyObject? current) where T : class
    {
        while (current != null)
        {
            if (current is FrameworkElement element && element.DataContext is T)
            {
                return element;
            }

            current = VisualTreeHelper.GetParent(current);
        }

        return null;
    }

    private static T? FindAncestor<T>(DependencyObject? current) where T : DependencyObject
    {
        while (current != null)
        {
            if (current is T match)
            {
                return match;
            }

            current = VisualTreeHelper.GetParent(current);
        }

        return null;
    }
}
