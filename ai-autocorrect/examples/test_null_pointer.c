// Test case: Null pointer dereference
#include <stdio.h>
#include <stdlib.h>

void process_data(int *ptr) {
    // CERT-C violation: No null check before dereference
    *ptr = 100;
    printf("Value: %d\n", *ptr);
}

int main() {
    int *data = NULL;
    
    // CERT-C violation: Passing null pointer
    process_data(data);
    
    // Another null pointer issue
    int *array = malloc(0);  // May return NULL
    array[0] = 42;  // Potential null dereference
    
    return 0;
}
