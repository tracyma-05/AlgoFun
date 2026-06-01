using System.Windows;
using System.Windows.Controls;

namespace AlgoFun.Games.Puzzle.Controls;

public class CalendarBox : ListBox
{
    static CalendarBox()
    {
        DefaultStyleKeyProperty.OverrideMetadata(typeof(CalendarBox), new FrameworkPropertyMetadata(typeof(CalendarBox)));
    }
}
