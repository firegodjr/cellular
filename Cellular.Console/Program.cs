using System.Diagnostics;
using System.Text;

internal class Program
{
    private static void Main(string[] args)
    {
        const string RULES = "B3/S23"; // Conway
        var BIRTH = new int[] {3};
        var SURVIVE = new int[] {2, 3};
        const int GRID_X = 32;
        const int GRID_Y = 32;
        var GridState = new bool[GRID_X, GRID_Y];

        GridState[14,16] = true;
        GridState[15,16] = true;
        GridState[16,16] = true;
        GridState[17,16] = true;
        GridState[18,16] = true;
        GridState[19,16] = true;

        var RenderThread = new Thread(RenderFunc);

        void DrawOnce()
        {
            Console.CursorLeft = 0;
            Console.CursorTop = 0;
            var sb = new StringBuilder();
            for (int y = 0; y < GRID_Y; y++)
            {
                for (int x = 0; x < GRID_X; x++)
                {
                    sb.Append(GridState[x, y] ? '#' : '.');
                }
                sb.AppendLine();
            }
            Console.Write(sb.ToString());
        }

        void RenderFunc()
        {
            Stopwatch sw = new Stopwatch();
            while (true)
            {
                sw.Restart();
                DrawOnce();
            }
        }

        Stopwatch sw = new Stopwatch();
        while (true)
        {
            sw.Restart();
            DrawOnce();
            var nextState = new bool[GRID_X, GRID_Y];
            for (int y = 0; y < GRID_Y; y++)
            {
                for (int x = 0; x < GRID_X; x++)
                {
                    Console.CursorLeft = x;
                    Console.CursorTop = y;
                    var n = 0;
                    // Find neighbor bounds and iterate thru to count neighbors
                    var nx = x-1 >= 0 ? x-1 : 0;
                    var ny = y-1 >= 0 ? y-1 : 0;
                    var nx2 = x+1 <= GRID_X-1 ? x+1 : GRID_X-1;
                    var ny2 = y+1 <= GRID_Y-1 ? y+1 : GRID_Y-1;
                    
                    for (; ny <= ny2; ny++) 
                    {
                        for (;nx <= nx2; nx++) 
                        {
                            if (GridState[nx, ny] && (nx != x || ny != y)) n++;
                        }
                    }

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
            Console.Read();
        }

        // RenderThread.Start();
    }
}
