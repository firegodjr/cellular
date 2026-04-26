using System.Diagnostics;
using System.Text;

internal class Program
{
    private static void Main(string[] args)
    {
        const string CONWAY = "B3/S23"; // Conway
        const string PRIMORDIAL = "B3/S123"; // Grows linear layers of "sludge"
        const string CRYSTALLIZE = "B2/S1234"; // Grows repeating intricate patterns that fill the buffer
        const string PLASMA = "B23/S78";
        var BIRTH = new int[] { 3 };
        var SURVIVE = new int[] { 2, 3 };
        int GRID_X = Console.BufferWidth*2;
        int GRID_Y = Console.BufferHeight*2-1;
        var GridState = new bool[GRID_X+2, GRID_Y+2];

        // line in center of grid
        // for (int x = 1; x < GRID_X+1; x++)
        //     GridState[x, GRID_Y/2] = true;

        // small central line (8 long)
        for (int i = 0; i < 8; i++)
            GridState[GRID_X/2, GRID_Y/2 + i] = true;
        
        // var rand = new Random();
        // for (int y = 1; y < GRID_Y+1; y++)
        //     for (int x = 1; x < GRID_X+1; x++)
        //         GridState[x,y] = rand.Next() % 2 == 1;

        void Draw()
        {
            Console.CursorLeft = 0;
            Console.CursorTop = 0;
            var sb = new StringBuilder();
            for (int y = 1; y < GRID_Y+1; y++)
            {
                for (int x = 1; x < GRID_X+1; x++)
                {
                    sb.Append(GridState[x, y] ? '█' : ' ');
                }
                sb.AppendLine();
            }
            Console.Write(sb.ToString());
        }

        // Quads for mini blocks
        var QUADS = new Dictionary<byte, char>() {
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
        var BLURRY = new Dictionary<byte, char>() {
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

        void MiniDraw(Dictionary<byte, char> charDict)
        {
            Console.CursorLeft = 0;
            Console.CursorTop = 0;
            // Iterate through 2x2 grid blocks and render them using ascii quadrant characterss
            var sb = new StringBuilder();
            for (int y = 1; y < GRID_Y+1; y += 2)
            {
                for (int x = 1; x < GRID_X+1; x += 2)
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

        while (true)
        {
            MiniDraw(QUADS);
            var nextState = new bool[GRID_X+2, GRID_Y+2];
            for (int y = 1; y < GRID_Y+1; y++)
            {
                for (int x = 1; x < GRID_X+1; x++)
                {
                    var n = 0;

                    if (GridState[x-1,y-1]) n++;
                    if (GridState[x,y-1]) n++;
                    if (GridState[x+1,y-1]) n++;
                    if (GridState[x-1,y]) n++;
                    if (GridState[x+1,y]) n++;
                    if (GridState[x-1,y+1]) n++;
                    if (GridState[x,y+1]) n++;
                    if (GridState[x+1,y+1]) n++;

                    if (GridState[x, y])
                    {
                        nextState[x,y] = SURVIVE.Contains(n);
                    }
                    else 
                    {
                        nextState[x,y] = BIRTH.Contains(n);
                    }
                }
            }
            GridState = nextState;
            Thread.Sleep(100);
        }

    }
}
