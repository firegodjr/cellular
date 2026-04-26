using System.Text;

namespace Cellular.Terminal;

public class Drawing
{
    // Quads for mini blocks
    public static readonly Dictionary<byte, char> QUADS = new Dictionary<byte, char>() {
        { 0, ' ' },
        { 1, '▗' },
        { 2, '▖' },
        { 3, '▄' },
        { 4, '▝' },
        { 5, '▐' },
        { 6, '▞' },
        { 7, '▟' },
        { 8, '▘' },
        { 9, '▚' },
        { 10, '▌' },
        { 11, '▙' },
        { 12, '▀' },
        { 13, '▜' },
        { 14, '▛' },
        { 15, '█' }
    };

    // Quads for mini blocks
    public static readonly Dictionary<byte, char> BLURRY = new Dictionary<byte, char>() {
        { 0, ' ' },
        { 1, '░' },
        { 2, '░' },
        { 3, '▒' },
        { 4, '░' },
        { 5, '▒' },
        { 6, '▒' },
        { 7, '▓' },
        { 8, '░' },
        { 9, '▒' },
        { 10, '▒' },
        { 11, '▓' },
        { 12, '▒' },
        { 13, '▓' },
        { 14, '▓' },
        { 15, '█' }
    };

    public static void MiniDraw(bool[,] GridState)
    {
        var charDict = QUADS;
        Console.CursorLeft = 0;
        Console.CursorTop = 0;
        // Iterate through 2x2 grid blocks and render them using ascii quadrant characterss
        var sb = new StringBuilder();
        for (int y = 1; y < GridState.GetLength(1)-1; y += 2)
        {
            for (int x = 1; x < GridState.GetLength(0)-1; x += 2)
            {
                var gs = GridState;
                byte lookup = 0;
                if (gs[x+1, y+1]) lookup |= 1 << 0;
                if (gs[x, y+1]) lookup |= 1 << 1;
                if (gs[x+1, y]) lookup |= 1 << 2;
                if (gs[x, y]) lookup |= 1 << 3;

                sb.Append(charDict[lookup]);
            }
            sb.AppendLine();
        }

        Console.Write(sb.ToString());
    }

    public static void BigDraw(bool[,] GridState)
    {
        Console.CursorLeft = 0;
        Console.CursorTop = 0;
        var sb = new StringBuilder();
        for (int y = 1; y < GridState.GetLength(1)-1; y++)
        {
            for (int x = 1; x < GridState.GetLength(0)-1; x++)
            {
                sb.Append(GridState[x, y] ? '█' : ' ');
            }
            sb.AppendLine();
        }
        Console.Write(sb.ToString());
    }
}
