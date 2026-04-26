namespace Cellular.Core;

public class Automata
{
    public HashSet<int> Birth = new HashSet<int>();
    public HashSet<int> Survive = new HashSet<int>();

    public Automata(string rules)
    {
        var parts = rules.Split('/');
        for (int i = 0; i < parts[0].Length; i++)
        {
            var b = parts[0][i];
            if(int.TryParse("" + b, out int result))
                Birth.Add(result);
        }

        for (int i = 0; i < parts[1].Length; i++)
        {
            var b = parts[1][i];
            if(int.TryParse("" + b, out int result))
                Survive.Add(result);
        }
    }

    public bool[,] GetNextState(bool[,] GridState)
    {
        int width = GridState.GetLength(0);
        int height = GridState.GetLength(1);
        var nextState = new bool[width, height];
        for (int y = 1; y < height-1; y++)
        {
            for (int x = 1; x < width-1; x++)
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
                    nextState[x,y] = this.Survive.Contains(n);
                }
                else 
                {
                    nextState[x,y] = this.Birth.Contains(n);
                }
            }
        }
        return nextState;
    }
}
