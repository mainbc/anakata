int main() {
    int s = 0;
    for (int w = 0; w < 4; w++)
        for (int z = 0; z < 4; z++)
            for (int y = 0; y < 4; y++)
                for (int x = 0; x < 4; x++)
                    m[x, y, z, w] = x + y + z + w;
    for (int w = 0; w < 4; w++)
        for (int z = 0; z < 4; z++)
            for (int y = 0; y < 4; y++)
                for (int x = 0; x < 4; x++)
                    s += m[x, y, z, w];
    printi(s);
    putc('\n');
    m[1000000, -5, 7, 99] = 42;
    printi(m[1000000, -5, 7, 99]);
    putc('\n');
    return 0;
}
