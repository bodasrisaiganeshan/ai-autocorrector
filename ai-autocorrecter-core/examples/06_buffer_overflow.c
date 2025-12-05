// Example 6: Buffer Overflow and Array Bounds
// This file has array access violations

#include <stdio.h>
#include <string.h>

int main() {
    int arr[5] = {1, 2, 3, 4, 5};
    
    // ERROR: Array index out of bounds
    for(int i = 0; i <= 5; i++) {
        printf("arr[%d] = %d\n", i, arr[i]);
    }
    
    char small_buffer[5];
    char large_string[] = "This is way too long for the buffer";
    
    // ERROR: Buffer overflow
    strcpy(small_buffer, large_string);
    
    // ERROR: Writing beyond array bounds
    int numbers[10];
    for(int i = 0; i < 15; i++) {
        numbers[i] = i * i;
    }
    
    printf("Buffer: %s\n", small_buffer);
    
    return 0;
}
