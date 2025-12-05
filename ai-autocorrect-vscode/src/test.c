#include <stdio.h>
#include <stdlib.h>

int main() {
    int n, i;
    long long even_sum = 0, odd_sum = 0; // Use long long for large sums

    printf("Enter a positive integer N: ");
    if (scanf("%d", &n) != 1) { // Validate input type
        printf("Invalid input. Please enter an integer.\n");
        return 1;
    }

    if (n <= 0) { // Validate positive range
        printf("N must be a positive integer greater than 0.\n");
        return 1;
    }

    // Loop from 1 to N and calculate sums
    for (i = 1; i <= n; i++) {
        if (i % 2 == 0) {
            even_sum += i;
        } else {
            odd_sum += i;
        }
    }

    // Display results
    printf("Sum of even numbers from 1 to %d = %lld\n", n, even_sum);
    printf("Sum of odd numbers from 1 to %d = %lld\n", n, odd_sum);

    return 0;
}
