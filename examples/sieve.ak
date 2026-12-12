int main() {
    int n = 60;
    for (int i = 2; i < n; i++) m[i] = 1;
    for (int i = 2; i * i < n; i++) {
        if (m[i]) {
            for (int j = i * i; j < n; j += i) m[j] = 0;
        }
    }
    for (int i = 2; i < n; i++) {
        if (m[i]) {
            printi(i);
            putc(' ');
        }
    }
    putc('\n');
    return 0;
}
