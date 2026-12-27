use crate::{Category, Entry, Group};

pub const CATEGORY: Category = Category {
    id: "number",
    name: "数论",
    summary: "质数、最大公约数和大指数的幂。",
    groups: &[
        Group {
            name: "质数",
            entries: &[
                Entry {
                    id: "number.eratosthenes",
                    name: "埃拉托斯特尼筛",
                    english: "Sieve of Eratosthenes",
                    summary: "划掉每个质数的倍数",
                    facts: &[("时间", "O(n log log n)"), ("空间", "O(n)")],
                    how: "从 2 开始，没被划掉的就是质数，把它的倍数全部划掉。从平方开始划就够了，更小的倍数已经划过。",
                    watch: "有些数会被划好几次，例如 30 被 2、3、5 各划一次。",
                    uses: "求一个范围内的所有质数。",
                },
                Entry {
                    id: "number.euler-sieve",
                    name: "欧拉筛",
                    english: "Linear sieve",
                    summary: "每个合数只划一次",
                    facts: &[("时间", "O(n)"), ("空间", "O(n)")],
                    how: "对每个数 i，用已知质数 p 划掉 i × p；p 能整除 i 时停下，保证每个合数只被它的最小质因数划掉。",
                    watch: "和埃氏筛比较“共划了几次”：这里正好等于合数的个数。",
                    uses: "同时要求最小质因数或欧拉函数的时候。",
                },
            ],
        },
        Group {
            name: "整数运算",
            entries: &[
                Entry {
                    id: "number.gcd",
                    name: "欧几里得算法",
                    english: "Euclidean algorithm",
                    summary: "辗转相除求最大公约数",
                    facts: &[("时间", "O(log min(a, b))"), ("空间", "O(1)")],
                    how: "a 和 b 的公约数，也是 b 和 a mod b 的公约数。不断用余数代替，余数为 0 时，除数就是答案。",
                    watch: "相邻的斐波那契数是最慢的输入，试试 987 和 610。",
                    uses: "约分、求最小公倍数、RSA。",
                },
                Entry {
                    id: "number.power",
                    name: "快速幂",
                    english: "Modular exponentiation",
                    summary: "按二进制位平方，少做乘法",
                    facts: &[("时间", "O(log 指数)"), ("空间", "O(1)")],
                    how: "把指数写成二进制。底数不断平方，指数的这一位是 1 时就乘进结果。每一步都取模，数不会变大。",
                    watch: "指数 200 只有 8 位，所以只要 8 轮，而不是 199 次乘法。",
                    uses: "RSA、Diffie–Hellman、质数测试。",
                },
            ],
        },
    ],
};
