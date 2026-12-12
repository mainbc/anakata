int main() {
    int c = getc();
    while (c != -1) {
        putc(c);
        c = getc();
    }
    return 0;
}
