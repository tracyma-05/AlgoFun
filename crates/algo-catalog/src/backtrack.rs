use crate::{Category, Entry, Group};

pub const CATEGORY: Category = Category {
    id: "backtrack",
    name: "回溯与递归",
    summary: "一步步试，走不通就退回上一步，换一个再试。",
    groups: &[
        Group {
            name: "约束满足",
            entries: &[
                Entry {
                    id: "backtrack.queens",
                    name: "N 皇后",
                    english: "N queens",
                    summary: "互不攻击地放 N 个皇后",
                    facts: &[("时间", "约 O(n!)"), ("8 皇后的解", "92 个")],
                    how: "每一行放一个，从左到右找不会被攻击的列；整行都不行，就退回上一行，把那个皇后往右挪。",
                    watch: "冲突越早发现，剪掉的分支越多。把“求几个解”设成 100，看完整的搜索。",
                    uses: "回溯法的经典例子。",
                },
                Entry {
                    id: "backtrack.sudoku",
                    name: "数独",
                    english: "Sudoku solver",
                    summary: "逐格填数，冲突就退回",
                    facts: &[("时间", "最坏指数级"), ("空间", "O(81)")],
                    how: "找第一个空格，从 1 到 9 试不冲突的数，再填下一格；没有数可填，就退回上一格换一个。",
                    watch: "退回往往成片出现：早先填错的一格，要很久以后才会暴露。",
                    uses: "排班、排课这类约束问题的缩影。",
                },
            ],
        },
        Group {
            name: "枚举与路径",
            entries: &[
                Entry {
                    id: "backtrack.permutations",
                    name: "全排列",
                    english: "Permutations",
                    summary: "列出所有可能的顺序",
                    facts: &[("时间", "O(n · n!)"), ("空间", "O(n)")],
                    how: "依次决定第一个、第二个……放谁：把候选的数换到当前位置，处理后面的，再换回来。",
                    watch: "每次“换回”都恢复原样，下一个候选才不会受影响。",
                    uses: "小规模的穷举，例如测试所有顺序。",
                },
                Entry {
                    id: "backtrack.knight",
                    name: "马踏棋盘",
                    english: "Knight's tour",
                    summary: "马走遍每一格，且只走一次",
                    facts: &[("时间", "朴素回溯是指数级"), ("Warnsdorff 规则", "通常接近 O(n²)")],
                    how: "每一步都走向出路最少的格子（Warnsdorff 规则），把难走的角落先走掉；万一走不通再退回。",
                    watch: "马先沿着边缘绕圈，最后才填中间。几乎不需要退回。",
                    uses: "哈密顿路径问题；说明好的启发规则有多重要。",
                },
            ],
        },
        Group {
            name: "递归",
            entries: &[Entry {
                id: "backtrack.hanoi",
                name: "汉诺塔",
                english: "Tower of Hanoi",
                summary: "一次移一个，大的不能压小的",
                facts: &[("移动次数", "2ⁿ − 1"), ("递归深度", "n")],
                how: "要移动 n 个盘子：先把上面 n−1 个移到备用柱，再移最大的，最后把 n−1 个移到它上面。",
                watch: "最小的盘子每隔一次就动一下；最大的只动一次，正好在一半的时候。",
                uses: "理解递归的最好例子。",
            }],
        },
    ],
};
