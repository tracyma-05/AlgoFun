using AlgoFun.Models;
using System.Collections.ObjectModel;

namespace AlgoFun.Commons
{
    public static class Constants
    {
        #region dialogs

        public const string RootIdentifier = "Root";

        public const string HostMessageBox = "HostMessageBoxView";

        public const string MessageBox = "MessageBoxView";

        #endregion

        #region region

        public const string MainRegion = "MainRegion";

        #endregion

        #region menu

        /// <summary>Local Serilog file log: top-level menu Logs, child Local-Logs.</summary>
        public const string AppLocalLog = "Logs/Local-Logs";
        public const string AppLocalLogIcon = "TextBoxSearchOutline/TextBoxSearchOutline";

        public const string Cron = "Tools/Cron";
        public const string CronIcon = "Tools/Schedule";

        public const string ThemeAppearance = "Settings/Theme";
        public const string ThemeAppearanceIcon = "Cog/Palette";

        public const string GamesPuzzle = "Games/Puzzle";
        public const string GamesMaze = "Games/Maze";
        public const string GamesMineSweeper = "Games/MineSweeper";
        public const string GamesPuzzleIcon = "GamepadVariant/Puzzle";
        public const string GamesMazeIcon = "GamepadVariant/VectorSquareRemove";
        public const string GamesMineSweeperIcon = "GamepadVariant/Mine";

        public const string FractalFractalDrawing = "Fractal/FractalDrawing";
        public const string FractalFractalDrawingIcon = "DrawPen/DrawPen";

        public const string AlgoIcon = "SortNumericAscending/SortNumericAscending";
        public const string AlgoBubbleSort = "Algo/BubbleSort";
        public const string AlgoBubbleV2Sort = "Algo/BubbleV2Sort";
        public const string AlgoBubbleCockTailSort = "Algo/BubbleCockTailSort";
        public const string AlgoSelectionSort = "Algo/SelectionSort";
        public const string AlgoInsertionSort = "Algo/InsertionSort";
        public const string AlgoInsertionV2Sort = "Algo/InsertionV2Sort";
        public const string AlgoShellSort = "Algo/ShellSort";
        public const string AlgoHeapSort = "Algo/HeapSort";
        public const string AlgoMergeRecursionSort = "Algo/MergeRecursionSort";
        public const string AlgoMergeNoRecursionSort = "Algo/MergeNoRecursionSort";
        public const string AlgoQuickSort = "Algo/QuickSort";
        public const string AlgoQuickRandomPivotSort = "Algo/QuickRandomPivotSort";
        public const string AlgoQuickTwoWaysSort = "Algo/QuickTwoWaysSort";
        public const string AlgoQuickThreeWaysSort = "Algo/QuickThreeWaysSort";
        public const string AlgoCountingSort = "Algo/CountingSort";
        public const string AlgoRadixSort = "Algo/RadixSort";
        public const string AlgoCombSort = "Algo/CombSort";
        public const string AlgoGnomeSort = "Algo/GnomeSort";
        public const string AlgoPancakeSort = "Algo/PancakeSort";
        public const string AlgoBucketSort = "Algo/BucketSort";
        public const string AlgoCycleSort = "Algo/CycleSort";

        public const string DataStructureMaxHeap = "DataStructure/MaxHeap";
        public const string DataStructureBsTree = "DataStructure/BSTree";
        public const string DataStructureAvlTree = "DataStructure/AVLTree";
        public const string DataStructureRbTree = "DataStructure/RBTree";
        public const string DataStructureSkipList = "DataStructure/SkipList";
        public const string DataStructureTwoThreeTree = "DataStructure/TwoThreeTree";
        public const string DataStructureBPlusTree = "DataStructure/BPlusTree";
        public const string DataStructureTrieTree = "DataStructure/TrieTree";
        public const string DataStructureBTree = "DataStructure/BTree";
        public const string DataStructureSplayTree = "DataStructure/SplayTree";
        public const string DataStructureMaxHeapIcon = "Graph/GoogleCirclesExtended";
        public const string DataStructureBsTreeIcon = "Graph/FamilyTree";
        public const string DataStructureAvlTreeIcon = "Graph/FileTree";
        public const string DataStructureRbTreeIcon = "Graph/FileTreeOutline";
        public const string DataStructureSkipListIcon = "Graph/SkipNext";
        public const string DataStructureTwoThreeTreeIcon = "Graph/SourceBranch";
        public const string DataStructureBPlusTreeIcon = "Graph/Database";
        public const string DataStructureTrieTreeIcon = "Graph/VectorPolyline";
        public const string DataStructureBTreeIcon = "Graph/Tree";
        public const string DataStructureSplayTreeIcon = "Graph/Sitemap";

        public const string GraphTraversal = "Graph/GraphTraversal";
        public const string GraphTraversalIcon = "Graph/GraphOutline";

        #endregion

        public static ObservableCollection<NavigationItem> NavigationItems = new();
    }
}
