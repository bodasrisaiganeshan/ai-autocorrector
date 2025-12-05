// Example 2: Null Pointer Dereference
// This file demonstrates pointer safety issues

#include <stdio.h>
#include <stdlib.h>

int main() {
    int *ptr = NULL;
    
    // ERROR: Dereferencing null pointer without check
    *ptr = 42;
    printf("Value: %d\n", *ptr);
    
    // Another null pointer issue
    int *data = (int*)malloc(sizeof(int));
    *data = 100;
    free(data);
    
    // ERROR: Use after free
    printf("Data: %d\n", *data);
    
    return 0;
}
