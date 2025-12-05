// Test case: Unsafe function usage
#include <stdio.h>
#include <string.h>

int main() {
    char buffer[10];
    
    // CERT-C violation: gets() is unsafe
    printf("Enter your name: ");
    gets(buffer);
    
    char dest[5];
    char src[] = "Hello, World!";
    
    // CERT-C violation: strcpy without bounds checking
    strcpy(dest, src);
    
    // CERT-C violation: sprintf without bounds checking
    sprintf(buffer, "Value: %d", 12345678);
    
    printf("Buffer: %s\n", buffer);
    
    return 0;
}
