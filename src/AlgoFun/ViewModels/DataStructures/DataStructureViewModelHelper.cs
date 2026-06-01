namespace AlgoFun.ViewModels.DataStructures;

internal static class DataStructureViewModelHelper
{
    public static bool TryParseKey(string? keyText, out int key)
    {
        if (string.IsNullOrWhiteSpace(keyText))
        {
            key = 0;
            return false;
        }

        return int.TryParse(keyText.Trim(), out key);
    }
}
