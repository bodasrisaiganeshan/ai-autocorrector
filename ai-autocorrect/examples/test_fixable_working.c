// Test file with fixable issues
#include <stdio.h>
#include <string.h>

int main() {
    char buffer[100];
    char dest[50];
    char src[] = "Hello, World!";
    
    // Fixable: unsafe gets() - confidence 100%
    printf("Enter your name: ");
    fgets(buffer, sizeof(buffer), stdin);
    
    // Fixable: unsafe strcpy() - confidence 95%
    strcpy(dest, src);
    
    // Fixable: unsafe sprintf() - confidence 95%
    sprintf(buffer, "Name: %s", buffer);
    
    printf("Result: %s\n", buffer);
    
    return 0;
}