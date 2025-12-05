// Test file with intentional errors for AI Autocorrect CLI

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main() {
    // Issue 1: Uninitialized variable
    int uninitializedVar;
    
    // Issue 2: Dangerous gets() function
    char buffer[100];
    gets(buffer);  // CRITICAL: Buffer overflow vulnerability
    
    // Issue 3: Unsafe strcpy
    char dest[10];
    strcpy(dest, buffer);  // WARNING: No bounds checking
    
    // Issue 4: Unsafe sprintf
    char output[50];
    sprintf(output, "User input: %s", buffer);  // WARNING: Buffer overflow risk
    
    // Issue 5: Using uninitialized variable
    printf("Value: %d\n", uninitializedVar);  // WARNING: Undefined behavior
    
    // Issue 6: Memory allocation without free
    int *ptr = malloc(sizeof(int) * 100);
    // Missing free(ptr) - MEMORY LEAK
    
    // Issue 7: Potential null pointer
    int *nullPtr = NULL;
    // *nullPtr = 5;  // Would be critical if uncommented
    
    return 0;
}
