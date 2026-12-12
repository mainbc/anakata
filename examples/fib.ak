int f(int n) {
    if (n < 2) return n;
    return f(n - 1) + f(n - 2);
}

int main() {
    for (int i = 0; i < 15; i++) {
        printi(f(i));
        putc(' ');
    }
    putc('\n');
    return 0;
}
