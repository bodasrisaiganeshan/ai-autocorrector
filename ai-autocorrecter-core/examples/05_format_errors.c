// Example 5: Format Specifier Mismatches
// This file has printf/scanf format issues

#include <stdio.h>

int main() {
    int num = 42;
    float pi = 3.14159;
    double big = 123.456;
    char ch = 'A';
    
    // ERROR: Using %d for float
    printf("Pi (wrong): %d\n", pi);
    
    // ERROR: Using %f for int
    printf("Number (wrong): %f\n", num);
    
    // ERROR: Using %c for int
    printf("Num as char: %c\n", num);
    
    // ERROR: Using %s for non-string
    printf("Double as string: %s\n", big);
    
    // Correct usage for comparison
    printf("Pi (correct): %f\n", pi);
    printf("Number (correct): %d\n", num);
    
    return 0;
}
