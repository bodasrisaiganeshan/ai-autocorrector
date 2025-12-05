// Test case: Format specifier mismatches
#include <stdio.h>

int main() {
    float pi = 3.14159;
    int count = 42;
    char *name = "John";
    
    // CERT-C violation: %d for float
    printf("Pi is: %d\n", pi);
    
    // CERT-C violation: %f for int
    printf("Count is: %f\n", count);
    
    // CERT-C violation: %d for string
    printf("Name: %d\n", name);
    
    // Correct usage
    printf("Pi is: %f\n", pi);
    printf("Count is: %d\n", count);
    printf("Name: %s\n", name);
    
    return 0;
}
