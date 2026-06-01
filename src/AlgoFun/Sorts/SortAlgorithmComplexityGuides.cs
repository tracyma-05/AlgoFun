namespace AlgoFun.Sorts;

/// <summary>各算法在不同数据分布下的平均时间复杂度说明。</summary>
public static class SortAlgorithmComplexityGuides
{
    private sealed record ComplexityByDataType(string Random, string NearlyOrdered, string Identical);

    private static readonly Dictionary<string, ComplexityByDataType> Notes = new(StringComparer.Ordinal)
    {
        ["BubbleSort"] = new("O(n²)", "O(n²)", "O(n²)"),
        ["BubbleV2Sort"] = new("O(n²)", "O(n)", "O(n)"),
        ["BubbleCockTailSort"] = new("O(n²)", "O(n)", "O(n)"),
        ["SelectionSort"] = new("O(n²)", "O(n²)", "O(n²)"),
        ["InsertionSort"] = new("O(n²)", "O(n)", "O(n)"),
        ["InsertionV2Sort"] = new("O(n²)", "O(n)", "O(n)"),
        ["ShellSort"] = new("O(n log n) ~ O(n^1.3)", "O(n log n)", "O(n log n)"),
        ["HeapSort"] = new("O(n log n)", "O(n log n)", "O(n log n)"),
        ["MergeRecursionSort"] = new("O(n log n)", "O(n log n)", "O(n log n)"),
        ["MergeNoRecursionSort"] = new("O(n log n)", "O(n log n)", "O(n log n)"),
        ["QuickSort"] = new("O(n log n)", "O(n log n)", "O(n log n)"),
        ["QuickRandomPivotSort"] = new("O(n log n)", "O(n log n)", "O(n log n)"),
        ["QuickTwoWaysSort"] = new("O(n log n)", "O(n log n)", "O(n log n)"),
        ["QuickThreeWaysSort"] = new("O(n log n)", "O(n log n)", "O(n)"),
        ["CountingSort"] = new("O(n + k)", "O(n + k)", "O(n + k)"),
        ["RadixSort"] = new("O(n · w)", "O(n · w)", "O(n · w)"),
        ["CombSort"] = new("O(n log n) ~ O(n^1.3)", "O(n log n)", "O(n log n)"),
        ["GnomeSort"] = new("O(n²)", "O(n)", "O(n)"),
        ["PancakeSort"] = new("O(n²)", "O(n²)", "O(n²)"),
        ["BucketSort"] = new("O(n)", "O(n)", "O(n)"),
        ["CycleSort"] = new("O(n²)", "O(n²)", "O(n)"),
    };

    public static string GetSection(string routeName)
    {
        if (!Notes.TryGetValue(routeName, out var note))
        {
            return """
                   【平均复杂度（随数据类型）】
                   · 随机数据：视实现与数据而定
                   · 近乎有序：视实现与数据而定
                   · 基本相等：视实现与数据而定
                   """;
        }

        return $"""
                【平均复杂度（随数据类型）】
                · 随机数据：{note.Random}
                · 近乎有序：{note.NearlyOrdered}
                · 基本相等：{note.Identical}
                """;
    }
}
