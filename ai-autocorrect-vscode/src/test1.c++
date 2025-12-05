#include <iostream>
#include <limits> // For numeric_limits
using namespace std;

// Function to safely read a number from the user
double readNumber(const string &prompt) {
    double num;
    while (true) {
        cout << prompt;
        cin >> num;

        // Check if input is valid
        if (cin.fail()) {
            cin.clear(); // Clear error flag
            cin.ignore(numeric_limits<streamsize>::max(), '\n'); // Discard invalid input
            cout << "Invalid input. Please enter a numeric value.\n";
        } else {
            return num;
        }
    }
}

int main() {
    // Read two numbers from the user
    double a = readNumber("Enter first number: ");
    double b = readNumber("Enter second number: ");

    // Perform calculations
    double sum = a + b;
    double diff = a - b;
    double prod = a * b;
    double quot;

    // Handle division by zero
    if (b != 0) {
        quot = a / b;
    } else {
        quot = numeric_limits<double>::quiet_NaN(); // Not-a-Number
    }

    // Display results
    cout << "\nResults:\n";
    cout << "Sum: " << sum << "\n";
    cout << "Difference: " << diff << "\n";
    cout << "Product: " << prod << "\n";
    if (b != 0)
        cout << "Quotient: " << quot << "\n";
    else
        cout << "Quotient: Undefined (division by zero)\n";

    return 0;
}
