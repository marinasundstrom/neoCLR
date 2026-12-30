var values = new List<int>();
for (int i = 0; i < 128; i++) values.Add(i);
int total = 0;
for (int i = 0; i < 128; i++) total += values[i];
Console.WriteLine(total);
