#include <iostream>
#include <limits> // For numeric_limits
using namespace std;

int main() {
    int start, end;

    // Input range with validation
    cout << "Enter the starting number: ";
    while (!(cin >> start)) {
        cout << "Invalid input. Please enter an integer: ";
        cin.clear();
        cin.ignore(numeric_limits<streamsize>::max(), '\n');
    }

    cout << "Enter the ending number: ";
    while (!(cin >> end)) {
        cout << "Invalid input. Please enter an integer: ";
        cin.clear();
        cin.ignore(numeric_limits<streamsize>::max(), '\n');
    }

    // Swap if start > end
    if (start > end) {
        swap(start, end);
    }

    long long sumEven = 0, sumOdd = 0;

    // Calculate sums
    for (int i = start; i <= end; ++i) {
        if (i % 2 == 0)
            sumEven += i;
        else
            sumOdd += i;
    

    // Output results
    cout << "Sum of even numbers between " << start << " and " << end << " is: " << sumEven << endl;
    cout << "Sum of odd numbers between " << start << " and " << end << " is: " << sumOdd << endl;

    return 0;
}
