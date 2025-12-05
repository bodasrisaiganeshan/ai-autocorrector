// Test case: Memory leak detection
#include <stdlib.h>
#include <stdio.h>

int main() {
    // Memory leak: malloc without free
    int *data = malloc(100 * sizeof(int));
    
    if (data != NULL) {
        data[0] = 42;
        printf("First element: %d\n", data[0]);
    }
    
    // Missing free(data);
    
    return 0;
}
