// Test case: Clean code (should pass with no issues)
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BUFFER_SIZE 100

int add(int a, int b) {
    return a + b;
}

int main(void) {
    // Properly initialized variables
    int x = 10;
    int y = 20;
    int result = add(x, y);
    
    printf("Result: %d\n", result);
    
    // Safe memory allocation with null check
    int *data = malloc(10 * sizeof(int));
    if (data == NULL) {
        fprintf(stderr, "Memory allocation failed\n");
        return 1;
    }
    
    // Initialize allocated memory
    for (int i = 0; i < 10; i++) {
        data[i] = i * i;
    }
    
    // Use safe string functions
    char buffer[BUFFER_SIZE];
    if (fgets(buffer, sizeof(buffer), stdin) != NULL) {
        printf("You entered: %s", buffer);
    }
    
    // Proper cleanup
    free(data);
    data = NULL;
    
    return 0;
}
