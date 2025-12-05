const { exec } = require('child_process');
const fs = require('fs');
const path = require('path');
const { promisify } = require('util');

const execAsync = promisify(exec);

/**
 * Analyze a C file using clang-tidy and cppcheck
 */
async function analyzeFile(filePath, options = {}) {
    // Validate file exists
    const absolutePath = path.resolve(filePath);

    if (!fs.existsSync(absolutePath)) {
        throw new Error(`File not found: ${absolutePath}`);
    }

    if (!absolutePath.endsWith('.c') && !absolutePath.endsWith('.h')) {
        throw new Error('Only .c and .h files are supported');
    }

    const issues = [];
    const sourceCode = fs.readFileSync(absolutePath, 'utf-8');

    // Run clang-tidy
    try {
        const clangResult = await runClangTidy(absolutePath);
        issues.push(...clangResult);
    } catch (err) {
        if (options.verbose) {
            console.log('clang-tidy not available or failed');
        }
    }

    // Run cppcheck
    try {
        const cppcheckResult = await runCppcheck(absolutePath);
        issues.push(...cppcheckResult);
    } catch (err) {
        if (options.verbose) {
            console.log('cppcheck not available or failed');
        }
    }

    // Add built-in pattern checks
    const patternIssues = runPatternChecks(sourceCode, absolutePath);
    issues.push(...patternIssues);

    // Remove duplicates
    const uniqueIssues = removeDuplicates(issues);

    // Sort by severity and line
    uniqueIssues.sort((a, b) => {
        const severityOrder = { critical: 0, warning: 1, info: 2 };
        const aSev = severityOrder[a.severity] || 2;
        const bSev = severityOrder[b.severity] || 2;
        if (aSev !== bSev) return aSev - bSev;
        return a.line - b.line;
    });

    // Calculate summary
    const summary = {
        total: uniqueIssues.length,
        critical: uniqueIssues.filter(i => i.severity === 'critical').length,
        warnings: uniqueIssues.filter(i => i.severity === 'warning').length,
        info: uniqueIssues.filter(i => i.severity === 'info').length
    };

    return {
        file: absolutePath,
        issues: uniqueIssues,
        summary
    };
}

/**
 * Run clang-tidy analyzer
 */
async function runClangTidy(filePath) {
    const issues = [];

    try {
        const { stdout, stderr } = await execAsync(
            `clang-tidy "${filePath}" --checks=* -- 2>&1`,
            { timeout: 30000 }
        );

        const output = stdout + stderr;
        const lines = output.split('\n');

        for (const line of lines) {
            // Parse clang-tidy output: file:line:col: severity: message
            const match = line.match(/^(.+?):(\d+):(\d+):\s*(warning|error|note):\s*(.+?)(?:\s*\[(.+?)\])?$/);
            if (match) {
                const [, file, lineNum, col, severity, message, rule] = match;
                issues.push({
                    line: parseInt(lineNum),
                    column: parseInt(col),
                    severity: severity === 'error' ? 'critical' : severity === 'warning' ? 'warning' : 'info',
                    message: message.trim(),
                    rule: rule || 'clang-tidy',
                    source: 'clang-tidy',
                    suggestion: getSuggestion(message, rule)
                });
            }
        }
    } catch (err) {
        // clang-tidy not available
    }

    return issues;
}

/**
 * Run cppcheck analyzer
 */
async function runCppcheck(filePath) {
    const issues = [];

    try {
        const { stdout, stderr } = await execAsync(
            `cppcheck --enable=all --template="{file}:{line}:{column}: {severity}: {message} [{id}]" "${filePath}" 2>&1`,
            { timeout: 30000 }
        );

        const output = stdout + stderr;
        const lines = output.split('\n');

        for (const line of lines) {
            const match = line.match(/^(.+?):(\d+):(\d+):\s*(error|warning|style|performance|portability|information):\s*(.+?)\s*\[(.+?)\]$/);
            if (match) {
                const [, file, lineNum, col, severity, message, rule] = match;

                let mappedSeverity = 'info';
                if (severity === 'error') mappedSeverity = 'critical';
                else if (severity === 'warning' || severity === 'performance') mappedSeverity = 'warning';

                issues.push({
                    line: parseInt(lineNum),
                    column: parseInt(col),
                    severity: mappedSeverity,
                    message: message.trim(),
                    rule: rule,
                    source: 'cppcheck',
                    suggestion: getSuggestion(message, rule)
                });
            }
        }
    } catch (err) {
        // cppcheck not available
    }

    return issues;
}

/**
 * Built-in pattern checks for common C issues
 */
function runPatternChecks(sourceCode, filePath) {
    const issues = [];
    const lines = sourceCode.split('\n');

    const patterns = [
        {
            regex: /\bgets\s*\(/,
            severity: 'critical',
            message: 'Unsafe gets() function detected - vulnerable to buffer overflow',
            rule: 'CERT-C: FIO34-C',
            suggestion: 'Use fgets(buffer, size, stdin) instead'
        },
        {
            regex: /\bstrcpy\s*\(/,
            severity: 'warning',
            message: 'strcpy() without bounds checking - potential buffer overflow',
            rule: 'CERT-C: STR31-C',
            suggestion: 'Use strncpy() or strlcpy() with proper size limits'
        },
        {
            regex: /\bsprintf\s*\(/,
            severity: 'warning',
            message: 'sprintf() without bounds checking - potential buffer overflow',
            rule: 'CERT-C: STR31-C',
            suggestion: 'Use snprintf() with buffer size limit'
        },
        {
            regex: /\bscanf\s*\(\s*"%s"/,
            severity: 'critical',
            message: 'scanf("%s") without width limit - buffer overflow risk',
            rule: 'CERT-C: FIO34-C',
            suggestion: 'Use scanf("%Ns", buffer) where N is buffer size - 1'
        },
        {
            regex: /malloc\s*\([^)]+\)\s*;[^}]*?(?!free)/,
            severity: 'warning',
            message: 'Possible memory leak - malloc without corresponding free',
            rule: 'CERT-C: MEM31-C',
            suggestion: 'Ensure every malloc() has a corresponding free()'
        },
        {
            regex: /\bfree\s*\([^)]+\)\s*;[^}]*?\1/,
            severity: 'critical',
            message: 'Possible double-free detected',
            rule: 'CERT-C: MEM30-C',
            suggestion: 'Set pointer to NULL after free()'
        },
        {
            regex: /int\s+\w+\s*;[^=]*printf.*%d/,
            severity: 'warning',
            message: 'Uninitialized variable may be used',
            rule: 'MISRA-C: Rule 9.1',
            suggestion: 'Initialize variables at declaration: int x = 0;'
        },
        {
            regex: /\*\s*NULL\b|\*\s*0\b/,
            severity: 'critical',
            message: 'Dereferencing NULL pointer',
            rule: 'CERT-C: EXP34-C',
            suggestion: 'Check pointer before dereferencing: if (ptr != NULL)'
        }
    ];

    lines.forEach((line, index) => {
        patterns.forEach(pattern => {
            if (pattern.regex.test(line)) {
                // Check if not already reported
                const exists = issues.some(i => i.line === index + 1 && i.rule === pattern.rule);
                if (!exists) {
                    issues.push({
                        line: index + 1,
                        column: 1,
                        severity: pattern.severity,
                        message: pattern.message,
                        rule: pattern.rule,
                        source: 'pattern-check',
                        suggestion: pattern.suggestion
                    });
                }
            }
        });
    });

    return issues;
}

/**
 * Get fix suggestion based on message/rule
 */
function getSuggestion(message, rule) {
    const suggestions = {
        'gets': 'Use fgets(buffer, sizeof(buffer), stdin) instead',
        'strcpy': 'Use strncpy() or strlcpy() with size limit',
        'sprintf': 'Use snprintf(buffer, sizeof(buffer), ...) instead',
        'scanf': 'Add width specifier: scanf("%99s", buffer)',
        'null': 'Add NULL check: if (ptr != NULL) { ... }',
        'uninitialized': 'Initialize variable at declaration',
        'malloc': 'Ensure matching free() call exists',
        'free': 'Set pointer to NULL after free: ptr = NULL;'
    };

    const lowerMessage = message.toLowerCase();
    for (const [key, suggestion] of Object.entries(suggestions)) {
        if (lowerMessage.includes(key)) {
            return suggestion;
        }
    }

    return '';
}

/**
 * Remove duplicate issues
 */
function removeDuplicates(issues) {
    const seen = new Set();
    return issues.filter(issue => {
        const key = `${issue.line}:${issue.message.substring(0, 50)}`;
        if (seen.has(key)) return false;
        seen.add(key);
        return true;
    });
}

module.exports = { analyzeFile };
