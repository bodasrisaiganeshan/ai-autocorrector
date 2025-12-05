// Example 4: Deprecated and Unsafe Functions
// This file uses deprecated/unsafe C library functions

#include <stdio.h>
#include <string.h>

int main() {
    char buffer[10];
    
    // ERROR: gets() is deprecated and unsafe (CERT-C violation)
    printf("Enter text: ");
    gets(buffer);
    
    char dest[20];
    char src[30] = "This is a very long string";
    
    // ERROR: strcpy without bounds checking
    strcpy(dest, src);
    
    // ERROR: sprintf without bounds checking
    char result[15];
    sprintf(result, "Number: %d", 123456789);
    
    printf("Buffer: %s\n", buffer);
    printf("Dest: %s\n", dest);
    printf("Result: %s\n", result);
    
    return 0;
}
