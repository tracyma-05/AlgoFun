use crate::{Category, Entry, Group};

pub const CATEGORY: Category = Category {
    id: "game",
    name: "游戏",
    summary: "可以自己玩，也可以看算法怎么做。",
    groups: &[
        Group {
            name: "谜题",
            entries: &[
                Entry {
                    id: "game.calendar",
                    name: "日历拼图",
                    english: "Calendar puzzle",
                    summary: "盖住所有格子，只露出今天",
                    facts: &[("有星期", "10 块，露出月、日、星期"), ("无星期", "8 块，露出月、日")],
                    how: "棋盘用一个 64 位整数表示，每格一位；放一块就是一次按位运算。求解时总是先填第一个空格，逐块、逐方向尝试，放不下就退回。",
                    watch: "",
                    uses: "位运算加回溯的例子，也是真实存在的木制玩具。",
                },
                Entry {
                    id: "game.mines",
                    name: "扫雷",
                    english: "Minesweeper",
                    summary: "数字是周围的地雷数",
                    facts: &[("打开空白格", "O(格数)，用栈向外扩散"), ("第一次点击", "一定安全")],
                    how: "打开一格，周围没有雷就把周围的格子也打开，一直扩散到有数字的边界。旗子数够了的数字，可以一次打开周围剩下的格子。",
                    watch: "",
                    uses: "扩散打开就是图的遍历。",
                },
            ],
        },
        Group {
            name: "模拟",
            entries: &[
                Entry {
                    id: "game.maze",
                    name: "迷宫",
                    english: "Maze",
                    summary: "生成迷宫，再找路走出去",
                    facts: &[("生成", "O(格数)"), ("求解", "O(格数)"), ("路线", "任意两点之间只有一条")],
                    how: "所有房间一开始都被墙隔开。每次打通一面墙，把一个新房间接进来，最后得到一棵生成树，所以没有环，也没有到不了的房间。",
                    watch: "换不同的生成方法，迷宫的“性格”完全不同。求解时，深度优先会一头走到底，广度优先一圈圈扩散，A* 会朝出口走。",
                    uses: "关卡生成；也是图的遍历最直观的样子。",
                },
                Entry {
                    id: "game.life",
                    name: "生命游戏",
                    english: "Conway's Game of Life",
                    summary: "两条规则，长出复杂的图案",
                    facts: &[("每一代", "O(格数)"), ("边界", "上下左右相连")],
                    how: "活细胞周围有 2 或 3 个活细胞就继续活，否则死去；空格周围正好 3 个活细胞就长出新的。所有格子同时变化。",
                    watch: "滑翔机会一直走下去；滑翔机枪每 30 代发射一个。",
                    uses: "元胞自动机：简单规则如何产生复杂行为。",
                },
            ],
        },
    ],
};
