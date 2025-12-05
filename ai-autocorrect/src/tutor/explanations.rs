use crate::tutor::TutorExplanation;
use std::collections::HashMap;

/// Get tutor explanation for a specific rule
pub fn get_tutor_explanation(rule_id: &str) -> Option<TutorExplanation> {
    let explanations = load_explanations();
    explanations.get(rule_id).cloned()
}

/// Load all tutor explanations
fn load_explanations() -> HashMap<String, TutorExplanation> {
    let mut explanations = HashMap::new();
    
    // STR31-C: gets() usage
    explanations.insert("STR31-C".to_string(), TutorExplanation {
        rule_id: "STR31-C".to_string(),
        title: "Never use gets() - Use fgets() instead".to_string(),
        simple_explanation: "The gets() function doesn't check how much data it reads, so it can write beyond your buffer and crash your program or create security holes.".to_string(),
        detailed_explanation: "The gets() function reads a line from stdin into a buffer without performing bounds checking. This means if the user enters more characters than the buffer can hold, gets() will write past the end of the buffer, causing a buffer overflow. This is a critical security vulnerability.".to_string(),
        why_it_matters: "Buffer overflows are one of the most common and dangerous security vulnerabilities. They can allow attackers to execute arbitrary code, steal data, or crash your application. gets() was removed from C11 standard precisely because of this danger.".to_string(),
        security_impact: "Attackers can exploit buffer overflows to inject malicious code, bypass security checks, or gain unauthorized access. This has been the root cause of countless real-world security breaches.".to_string(),
        standard_reference: "CERT-C: STR31-C, CWE-242, C11 removed gets()".to_string(),
        good_example: r#"char buffer[100];
if (fgets(buffer, sizeof(buffer), stdin) != NULL) {
    // Safe! fgets() respects buffer size
    printf("You entered: %s", buffer);
}"#.to_string(),
        bad_example: r#"char buffer[100];
gets(buffer);  // DANGEROUS! No size check
printf("You entered: %s", buffer);"#.to_string(),
        common_mistakes: vec![
            "\"My buffer is big enough\" - You can't control how much users type".to_string(),
            "\"I'll validate the input later\" - Too late! Overflow already happened".to_string(),
            "\"It's just a practice program\" - Bad habits become permanent".to_string(),
        ],
        related_rules: vec![
            "STR35-C: Null-terminate byte strings".to_string(),
            "ARR38-C: Do not add or subtract an integer from an array pointer".to_string(),
        ],
        learn_more_url: "https://wiki.sei.cmu.edu/confluence/display/c/STR31-C".to_string(),
    });
    
    // EXP34-C: Null pointer dereference
    explanations.insert("EXP34-C".to_string(), TutorExplanation {
        rule_id: "EXP34-C".to_string(),
        title: "Always check pointers before using them".to_string(),
        simple_explanation: "Dereferencing a null pointer (using *ptr when ptr is NULL) causes your program to crash with a segmentation fault.".to_string(),
        detailed_explanation: "In C, pointers can be NULL, which means they don't point to any valid memory location. If you try to read or write through a NULL pointer, you're accessing invalid memory, which causes undefined behavior - usually an immediate crash.".to_string(),
        why_it_matters: "Null pointer dereferences are one of the most common causes of program crashes. In production systems, they lead to service outages, data loss, and poor user experience. Always validate pointers before use.".to_string(),
        security_impact: "While typically causing crashes, null pointer dereferences can sometimes be exploited by attackers to cause denial of service or, in rare cases, gain control of program execution.".to_string(),
        standard_reference: "CERT-C: EXP34-C, ISO/IEC 9899:2011 §6.5.3.2".to_string(),
        good_example: r#"int *ptr = malloc(sizeof(int));
if (ptr != NULL) {
    *ptr = 42;  // Safe! We checked first
    printf("Value: %d\n", *ptr);
    free(ptr);
} else {
    fprintf(stderr, "Memory allocation failed\n");
}"#.to_string(),
        bad_example: r#"int *ptr = malloc(sizeof(int));
*ptr = 42;  // CRASH! What if malloc failed?
printf("Value: %d\n", *ptr);"#.to_string(),
        common_mistakes: vec![
            "Assuming malloc() always succeeds - It can return NULL when out of memory".to_string(),
            "Not checking function return values that can return NULL".to_string(),
            "Using pointer after free() without setting it to NULL".to_string(),
        ],
        related_rules: vec![
            "MEM30-C: Do not access freed memory".to_string(),
            "MEM31-C: Free dynamically allocated memory".to_string(),
        ],
        learn_more_url: "https://wiki.sei.cmu.edu/confluence/display/c/EXP34-C".to_string(),
    });
    
    // MEM31-C: Memory leak
    explanations.insert("MEM31-C".to_string(), TutorExplanation {
        rule_id: "MEM31-C".to_string(),
        title: "Free all dynamically allocated memory".to_string(),
        simple_explanation: "When you allocate memory with malloc(), you must free it with free(). Forgetting to free causes memory leaks.".to_string(),
        detailed_explanation: "Memory allocated with malloc(), calloc(), or realloc() stays allocated until you explicitly free it. If you don't free memory before your program exits or loses the pointer, that memory is leaked - it can't be used but also can't be freed.".to_string(),
        why_it_matters: "Memory leaks cause your program to use more and more memory over time, eventually leading to system slowdowns, crashes, or even system-wide performance issues. In long-running applications like servers, even small leaks can accumulate to gigabytes.".to_string(),
        security_impact: "Memory exhaustion can lead to denial of service. Additionally, memory leaks can sometimes expose sensitive data that remains in memory longer than intended.".to_string(),
        standard_reference: "CERT-C: MEM31-C, CWE-401: Memory Leak".to_string(),
        good_example: r#"void process_data() {
    int *data = malloc(1000 * sizeof(int));
    if (data == NULL) return;
    
    // Use data...
    
    free(data);  // Always free before returning!
    data = NULL;  // Good practice
}"#.to_string(),
        bad_example: r#"void process_data() {
    int *data = malloc(1000 * sizeof(int));
    if (data == NULL) return;
    
    // Use data...
    
    return;  // LEAK! Forgot to free
}"#.to_string(),
        common_mistakes: vec![
            "Early returns without freeing - Use goto cleanup or free before each return".to_string(),
            "Losing the pointer - Store it in a variable you can access later".to_string(),
            "Forgetting to free in error paths - Check all code paths".to_string(),
        ],
        related_rules: vec![
            "MEM30-C: Do not access freed memory".to_string(),
            "MEM34-C: Only free memory allocated dynamically".to_string(),
        ],
        learn_more_url: "https://wiki.sei.cmu.edu/confluence/display/c/MEM31-C".to_string(),
    });
    
    // Rule 9.1: Uninitialized variable
    explanations.insert("Rule 9.1".to_string(), TutorExplanation {
        rule_id: "Rule 9.1".to_string(),
        title: "Always initialize variables before use".to_string(),
        simple_explanation: "Using a variable before giving it a value leads to unpredictable behavior because it contains random garbage data.".to_string(),
        detailed_explanation: "In C, local variables are not automatically initialized. They contain whatever data happened to be in that memory location before. Reading an uninitialized variable is undefined behavior - it could be 0, could be garbage, could be different each time you run the program.".to_string(),
        why_it_matters: "Uninitialized variables cause bugs that are hard to reproduce because they work sometimes and fail other times. This makes debugging extremely difficult. In security-critical code, they can also leak sensitive information.".to_string(),
        security_impact: "Uninitialized variables can leak sensitive data from previous operations or create unpredictable program behavior that attackers can exploit.".to_string(),
        standard_reference: "MISRA-C: Rule 9.1, CWE-457: Use of Uninitialized Variable".to_string(),
        good_example: r#"int calculate_sum(int arr[], int size) {
    int sum = 0;  // Initialize!
    for (int i = 0; i < size; i++) {
        sum += arr[i];
    }
    return sum;
}"#.to_string(),
        bad_example: r#"int calculate_sum(int arr[], int size) {
    int sum;  // UNDEFINED! Contains garbage
    for (int i = 0; i < size; i++) {
        sum += arr[i];  // Adding to garbage
    }
    return sum;
}"#.to_string(),
        common_mistakes: vec![
            "\"It worked in my test\" - Undefined behavior can appear to work by luck".to_string(),
            "Thinking the compiler initializes to zero - Only global/static variables are zeroed".to_string(),
            "Initializing in some code paths but not others".to_string(),
        ],
        related_rules: vec![
            "Rule 8.1: Types shall be explicitly specified".to_string(),
            "Rule 9.3: Arrays should be initialized".to_string(),
        ],
        learn_more_url: "https://www.misra.org.uk/".to_string(),
    });
    
    explanations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_explanation() {
        let exp = get_tutor_explanation("STR31-C");
        assert!(exp.is_some());
        
        let exp = exp.unwrap();
        assert_eq!(exp.rule_id, "STR31-C");
        assert!(!exp.good_example.is_empty());
        assert!(!exp.bad_example.is_empty());
    }
    
    #[test]
    fn test_all_rules_have_explanations() {
        let rules = vec!["STR31-C", "EXP34-C", "MEM31-C", "Rule 9.1"];
        
        for rule in rules {
            let exp = get_tutor_explanation(rule);
            assert!(exp.is_some(), "Missing explanation for {}", rule);
        }
    }
}
