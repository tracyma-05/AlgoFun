using System.Windows;

namespace AlgoFun.Views.Algo;

public partial class SortAlgorithmGuideWindow : Window
{
    public SortAlgorithmGuideWindow(string title, string content)
    {
        InitializeComponent();
        Title = title;
        TitleTextBlock.Text = title;
        ContentTextBlock.Text = content;
    }

    private void CloseButton_Click(object sender, RoutedEventArgs e)
    {
        Close();
    }
}
