using AlgoFun.FractalDrawing.Renders;

namespace AlgoFun.FractalDrawing;

public static class FractalAlgorithmNames
{
    private static readonly string[] OrderedTypeNames =
    [
        nameof(TreeRender),
        nameof(SnowFlakeRender),
        nameof(KochCurveRender),
        nameof(DragonCurveRender),
        nameof(CantorSetRender),
        nameof(HilbertCurveRender),
        nameof(SierpinskiTriangleRender),
        nameof(SierpinskiCarpetRender),
        nameof(BarnsleyFernRender),
        nameof(FractalPlantRender),
        nameof(PeanoCurveRender),
        nameof(GosperCurveRender),
        nameof(MandelbrotRender),
        nameof(JuliaSetRender),
    ];

    private static readonly Dictionary<string, string> DisplayNames = new(StringComparer.Ordinal)
    {
        [nameof(TreeRender)] = "分形树",
        [nameof(SnowFlakeRender)] = "科赫雪花",
        [nameof(KochCurveRender)] = "科赫曲线",
        [nameof(DragonCurveRender)] = "龙曲线",
        [nameof(CantorSetRender)] = "康托尔集",
        [nameof(HilbertCurveRender)] = "希尔伯特曲线",
        [nameof(SierpinskiTriangleRender)] = "谢尔宾斯基三角形",
        [nameof(SierpinskiCarpetRender)] = "谢尔宾斯基地毯",
        [nameof(BarnsleyFernRender)] = "巴恩斯利蕨",
        [nameof(FractalPlantRender)] = "分形植物",
        [nameof(PeanoCurveRender)] = "皮亚诺曲线",
        [nameof(GosperCurveRender)] = "戈斯珀曲线",
        [nameof(MandelbrotRender)] = "曼德博集合",
        [nameof(JuliaSetRender)] = "茱莉亚集合",
    };

    public static IReadOnlyList<string> GetOrderedTypeNames() => OrderedTypeNames;

    public static string GetDisplayName(string renderTypeName)
    {
        return DisplayNames.TryGetValue(renderTypeName, out var name) ? name : renderTypeName;
    }
}
