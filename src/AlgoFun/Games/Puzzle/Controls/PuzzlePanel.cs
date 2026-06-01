using AlgoFun.Games.Puzzle.Models;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;

namespace AlgoFun.Games.Puzzle.Controls;

public class PuzzlePanel : Control
{
    static PuzzlePanel()
    {
        DefaultStyleKeyProperty.OverrideMetadata(typeof(PuzzlePanel), new FrameworkPropertyMetadata(typeof(PuzzlePanel)));
    }

    public DateTime? SelectedDate
    {
        get => (DateTime?)GetValue(SelectedDateProperty);
        set => SetValue(SelectedDateProperty, value);
    }

    public static readonly DependencyProperty SelectedDateProperty =
        DependencyProperty.Register(nameof(SelectedDate), typeof(DateTime?), typeof(PuzzlePanel),
            new PropertyMetadata(null, OnDisplayChanged));

    public IList<DeskModel>? PuzzleItems
    {
        get => (IList<DeskModel>?)GetValue(PuzzleItemsProperty);
        set => SetValue(PuzzleItemsProperty, value);
    }

    public static readonly DependencyProperty PuzzleItemsProperty =
        DependencyProperty.Register(nameof(PuzzleItems), typeof(IList<DeskModel>), typeof(PuzzlePanel),
            new PropertyMetadata(OnDisplayChanged));

    public IList<DeskModel>? PreviewOverlayItems
    {
        get => (IList<DeskModel>?)GetValue(PreviewOverlayItemsProperty);
        set => SetValue(PreviewOverlayItemsProperty, value);
    }

    public static readonly DependencyProperty PreviewOverlayItemsProperty =
        DependencyProperty.Register(nameof(PreviewOverlayItems), typeof(IList<DeskModel>), typeof(PuzzlePanel),
            new PropertyMetadata(OnDisplayChanged));

    public bool IsPreviewValid
    {
        get => (bool)GetValue(IsPreviewValidProperty);
        set => SetValue(IsPreviewValidProperty, value);
    }

    public static readonly DependencyProperty IsPreviewValidProperty =
        DependencyProperty.Register(nameof(IsPreviewValid), typeof(bool), typeof(PuzzlePanel),
            new PropertyMetadata(true, OnDisplayChanged));

    public int Rows
    {
        get => (int)GetValue(RowsProperty);
        set => SetValue(RowsProperty, value);
    }

    public static readonly DependencyProperty RowsProperty =
        DependencyProperty.Register(nameof(Rows), typeof(int), typeof(PuzzlePanel), new PropertyMetadata(8));

    public int Columns
    {
        get => (int)GetValue(ColumnsProperty);
        set => SetValue(ColumnsProperty, value);
    }

    public static readonly DependencyProperty ColumnsProperty =
        DependencyProperty.Register(nameof(Columns), typeof(int), typeof(PuzzlePanel), new PropertyMetadata(8));

    private CalendarBox? _calendarBox;

    public override void OnApplyTemplate()
    {
        base.OnApplyTemplate();
        _calendarBox = (CalendarBox?)GetTemplateChild("PART_ListBox");
        RefreshDisplay();
    }

    private static void OnDisplayChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is PuzzlePanel panel)
        {
            panel.RefreshDisplay();
        }
    }

    public void RefreshDisplay() => GenerateCalendar();

    private void GenerateCalendar()
    {
        if (PuzzleItems == null || PuzzleItems.Count == 0 || _calendarBox == null)
        {
            return;
        }

        var previewByIndex = BuildPreviewIndexMap();

        _calendarBox.Items.Clear();
        for (var index = 0; index < PuzzleItems.Count; index++)
        {
            var item = PuzzleItems[index];
            var boxItem = new CalendarBoxItem();

            if (previewByIndex.TryGetValue(index, out var preview))
            {
                boxItem.Background = preview;
            }
            else
            {
                boxItem.Background = item.Background;
            }

            if (!string.IsNullOrEmpty(item.Content))
            {
                boxItem.Content = item.Content;
            }

            _calendarBox.Items.Add(boxItem);
        }
    }

    private Dictionary<int, Brush> BuildPreviewIndexMap()
    {
        var map = new Dictionary<int, Brush>();
        if (PreviewOverlayItems == null || PreviewOverlayItems.Count == 0)
        {
            return map;
        }

        var opacity = 0.55;
        foreach (var preview in PreviewOverlayItems)
        {
            var index = preview.ColumnNumber + preview.RowNumber * Columns;
            if (preview.Background is SolidColorBrush solid)
            {
                map[index] = new SolidColorBrush(solid.Color) { Opacity = opacity };
            }
            else if (preview.Background != null)
            {
                var brush = preview.Background.Clone();
                brush.Opacity = opacity;
                map[index] = brush;
            }
            else
            {
                map[index] = new SolidColorBrush(
                    IsPreviewValid ? Color.FromArgb((byte)(255 * opacity), 100, 200, 100) : Color.FromArgb((byte)(255 * opacity), 220, 80, 80));
            }
        }

        return map;
    }
}
