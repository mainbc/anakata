int s(int n) {
    if (n == 0) return 0;
    return n + s(n - 1);
}
int main() {
    printi(s(90000));
    putc('\n');
    return 0;
}
