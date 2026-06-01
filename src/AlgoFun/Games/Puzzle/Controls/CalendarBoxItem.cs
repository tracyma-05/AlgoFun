using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Games.Puzzle.Controls;

public class CalendarBoxItem : ListBoxItem
{
    static CalendarBoxItem()
    {
        DefaultStyleKeyProperty.OverrideMetadata(typeof(CalendarBoxItem), new FrameworkPropertyMetadata(typeof(CalendarBoxItem)));
    }
}
