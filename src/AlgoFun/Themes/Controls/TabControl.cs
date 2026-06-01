using System.Windows;

namespace AlgoFun.Themes.Controls
{
    internal class TabControl : System.Windows.Controls.TabControl
    {
        protected override bool IsItemItsOwnContainerOverride(object item)
        {
            return item is TabCloseItem;
        }

        protected override DependencyObject GetContainerForItemOverride()
        {
            return new TabCloseItem();
        }
    }
}