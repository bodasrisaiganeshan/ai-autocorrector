// Sample C file for testing the analyzer
#include <stdio.h>
#include <stdlib.h>

int main() {
    int x;  // Uninitialized variable (MISRA-C warning)
    int *ptr = NULL;
    
    // Null pointer dereference (CERT-C critical)
    *ptr = 10;
    
    // Using unsafe gets() function (CERT-C critical)
    char buffer[10];
    gets(buffer);
    
    // Format specifier mismatch
    float value = 3.14;
    printf("%d\n", value);
    
    // Memory leak (malloc without free)
    int *data = malloc(100 * sizeof(int));
    
    return 0;
}
