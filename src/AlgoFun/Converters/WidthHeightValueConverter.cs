using System.Globalization;
using System.Windows.Data;
using System.Windows.Markup;

namespace AlgoFun.Converters;

public class WidthHeightValueConverter : MarkupExtension, IValueConverter
{
    public object Convert(object value, Type targetType, object parameter, CultureInfo culture)
    {
        if (value is double originalValue && parameter is string parameterString)
        {
            if (originalValue <= 0) return (int)originalValue;
            var data = parameterString.Split('-');
            if (data.Length == 2
                && double.TryParse(data[1], out var margin)
                && double.TryParse(data[0], out var percent))
            {
                return (int)((originalValue - margin) * percent);
            }
        }

        return value is int i ? i : 0;
    }

    public object ConvertBack(object value, Type targetType, object parameter, CultureInfo culture)
    {
        throw new NotImplementedException();
    }

    public override object ProvideValue(IServiceProvider serviceProvider) => this;
}
