using System.Diagnostics;
using System.Text;

internal class Program
{
    private static void Main(string[] args)
    {
        const string CONWAY = "B3/S23"; // Conway
        const string PRIMORDIAL = "B3/S123"; // Grows linear layers of "sludge"
        const string CRYSTALLIZE = "B2/S1234"; // Grows repeating intricate patterns that fill the buffer
        var BIRTH = new int[] {3};
        var SURVIVE = new int[] { 2, 3 };
        int GRID_X = Console.BufferWidth;
        int GRID_Y = Console.BufferHeight-1;
        var GridState = new bool[GRID_X+2, GRID_Y+2];
        
        var rand = new Random();
        for (int y = 1; y < GRID_Y+1; y++)
            for (int x = 1; x < GRID_X+1; x++)
                GridState[x,y] = rand.Next() % 2 == 1;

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

        while (true)
        {
            Draw();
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
