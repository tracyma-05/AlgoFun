namespace AlgoFun.Sorts;

public static class SortAlgorithmNames
{
    private static readonly Dictionary<string, string> DisplayNames = new(StringComparer.Ordinal)
    {
        ["BubbleSort"] = "冒泡排序",
        ["BubbleV2Sort"] = "冒泡排序 B",
        ["BubbleCockTailSort"] = "鸡尾酒排序",
        ["SelectionSort"] = "选择排序",
        ["InsertionSort"] = "插入排序",
        ["InsertionV2Sort"] = "插入排序 B",
        ["ShellSort"] = "希尔排序",
        ["HeapSort"] = "堆排序",
        ["MergeRecursionSort"] = "归并排序（递归）",
        ["MergeNoRecursionSort"] = "归并排序（非递归）",
        ["QuickSort"] = "快速排序",
        ["QuickRandomPivotSort"] = "快速排序（随机枢轴）",
        ["QuickTwoWaysSort"] = "双路快速排序",
        ["QuickThreeWaysSort"] = "三路快速排序",
        ["CountingSort"] = "计数排序",
        ["RadixSort"] = "基数排序",
        ["CombSort"] = "梳排序",
        ["GnomeSort"] = "地精排序",
        ["PancakeSort"] = "煎饼排序",
        ["BucketSort"] = "桶排序",
        ["CycleSort"] = "循环排序",
        ["MaxHeap"] = "最大堆",
        ["BSTree"] = "二叉搜索树",
        ["AVLTree"] = "AVL 树",
        ["RBTree"] = "红黑树",
        ["SkipList"] = "跳表",
        ["TwoThreeTree"] = "2-3 树",
        ["BPlusTree"] = "B+ 树",
        ["TrieTree"] = "字典树",
        ["BTree"] = "B 树",
        ["SplayTree"] = "伸展树",
        ["DataStructure"] = "数据结构",
        ["FractalDrawing"] = "分形绘制",
        ["Puzzle"] = "日历拼图",
        ["Maze"] = "迷宫",
        ["MineSweeper"] = "扫雷",
        ["Cron"] = "定时任务",
        ["Theme"] = "主题外观",
        ["Local-Logs"] = "本地日志",
        ["GraphTraversal"] = "图遍历可视化",
    };

    private static readonly Dictionary<string, string> GroupDisplayNames = new(StringComparer.Ordinal)
    {
        ["Graph"] = "图算法",
        ["DataStructure"] = "数据结构",
        ["Fractal"] = "分形绘图",
        ["Algo"] = "排序算法",
        ["Games"] = "游戏",
        ["Tools"] = "工具",
        ["Settings"] = "设置",
        ["Logs"] = "日志",
    };

    public static string GetDisplayName(string routeName)
    {
        return DisplayNames.TryGetValue(routeName, out var name) ? name : routeName;
    }

    public static string GetGroupDisplayName(string groupKey)
    {
        return GroupDisplayNames.TryGetValue(groupKey, out var name) ? name : groupKey;
    }
}