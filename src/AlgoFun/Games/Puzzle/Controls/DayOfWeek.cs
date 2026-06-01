using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Games.Puzzle.Controls;

public class DayOfWeek : Label
{
    static DayOfWeek()
    {
        DefaultStyleKeyProperty.OverrideMetadata(typeof(DayOfWeek), new FrameworkPropertyMetadata(typeof(DayOfWeek)));
    }
}
