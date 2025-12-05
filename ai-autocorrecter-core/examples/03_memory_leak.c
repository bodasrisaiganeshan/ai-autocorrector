// Example 3: Memory Leaks
// This file has memory management issues

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void leaky_function() {
    char *buffer = (char*)malloc(100);
    strcpy(buffer, "Hello, World!");
    printf("%s\n", buffer);
    // ERROR: Missing free(buffer)
}

int main() {
    int *numbers = (int*)malloc(10 * sizeof(int));
    
    for(int i = 0; i < 10; i++) {
        numbers[i] = i * 2;
    }
    
    // ERROR: Forgot to free numbers
    
    leaky_function();
    
    return 0;
}
