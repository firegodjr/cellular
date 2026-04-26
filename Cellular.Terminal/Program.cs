using System.Diagnostics;
using System.Text;
using Cellular.Core;
using Cellular.Terminal;

internal class Program
{
    private static void Main(string[] args)
    {
        const string CONWAY = "B3/S23"; // Conway
        const string PRIMORDIAL = "B3/S123"; // Grows linear layers of "sludge"
        const string CRYSTALLIZE = "B2/S1234"; // Grows repeating intricate patterns that fill the buffer
        const string PLASMA = "B23/S78";
        int GRID_X = Console.BufferWidth*2;
        int GRID_Y = Console.BufferHeight*2-1;
        var GridState = new bool[GRID_X+2, GRID_Y+2];

        var automata = new Automata(CONWAY);

        // line in center of grid
        // for (int x = 1; x < GRID_X+1; x++)
        //     GridState[x, GRID_Y/2] = true;

        // small central line (8 long)
        // for (int i = 0; i < 8; i++)
        //     GridState[GRID_X/2, GRID_Y/2 + i] = true;
        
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
            Drawing.MiniDraw(GridState);
            GridState = automata.GetNextState(GridState);
            Thread.Sleep(100);
        }

    }
}
