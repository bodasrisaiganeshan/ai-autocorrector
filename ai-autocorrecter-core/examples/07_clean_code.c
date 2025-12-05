// Example 7: Clean Code (No Errors)
// This file follows best practices and should pass all checks

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BUFFER_SIZE 100

int safe_add(int a, int b, int *result) {
    if (result == NULL) {
        return -1;
    }
    *result = a + b;
    return 0;
}

int main() {
    // Proper null checking
    int *ptr = (int*)malloc(sizeof(int));
    if (ptr == NULL) {
        fprintf(stderr, "Memory allocation failed\n");
        return 1;
    }
    
    *ptr = 42;
    printf("Value: %d\n", *ptr);
    
    // Proper cleanup
    free(ptr);
    ptr = NULL;
    
    // Safe string operations
    char buffer[BUFFER_SIZE];
    const char *message = "Hello, World!";
    strncpy(buffer, message, BUFFER_SIZE - 1);
    buffer[BUFFER_SIZE - 1] = '\0';
    
    printf("Message: %s\n", buffer);
    
    // Safe function usage
    int result;
    if (safe_add(10, 20, &result) == 0) {
        printf("Sum: %d\n", result);
    }
    
    // Proper array bounds
    int numbers[10];
    for (int i = 0; i < 10; i++) {
        numbers[i] = i * 2;
    }
    
    return 0;
}
