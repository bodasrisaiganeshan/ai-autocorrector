const chalk = require('chalk');

/**
 * Format and display the analysis report
 */
function formatReport(result, options = {}) {
    const { file, issues, summary } = result;

    // File header
    console.log();
    console.log(chalk.bold.white(`📁 File: ${file}`));
    console.log(chalk.gray('─'.repeat(60)));
    console.log();

    if (issues.length === 0) {
        console.log(chalk.green.bold('  ✅ No issues found! Your code looks clean.'));
        console.log();
        return;
    }

    // Group issues by severity
    const critical = issues.filter(i => i.severity === 'critical');
    const warnings = issues.filter(i => i.severity === 'warning');
    const info = issues.filter(i => i.severity === 'info');

    // Display critical issues
    if (critical.length > 0) {
        console.log(chalk.red.bold(`  🔴 CRITICAL ISSUES (${critical.length})`));
        console.log();
        critical.forEach((issue, idx) => {
            displayIssue(issue, idx + 1, 'red');
        });
    }

    // Display warnings
    if (warnings.length > 0) {
        console.log(chalk.yellow.bold(`  ⚠️  WARNINGS (${warnings.length})`));
        console.log();
        warnings.forEach((issue, idx) => {
            displayIssue(issue, idx + 1, 'yellow');
        });
    }

    // Display info
    if (info.length > 0 && options.verbose) {
        console.log(chalk.blue.bold(`  ℹ️  INFO (${info.length})`));
        console.log();
        info.forEach((issue, idx) => {
            displayIssue(issue, idx + 1, 'blue');
        });
    }

    // Summary
    console.log(chalk.gray('─'.repeat(60)));
    console.log();
    console.log(chalk.bold('  📊 SUMMARY'));
    console.log();
    console.log(`     Total Issues: ${chalk.bold(summary.total)}`);
    console.log(`     ${chalk.red('●')} Critical: ${chalk.red.bold(summary.critical)}`);
    console.log(`     ${chalk.yellow('●')} Warnings: ${chalk.yellow.bold(summary.warnings)}`);
    console.log(`     ${chalk.blue('●')} Info: ${chalk.blue.bold(summary.info)}`);
    console.log();

    // Status
    if (summary.critical > 0) {
        console.log(chalk.red.bold('  ❌ Code has critical issues that must be fixed!'));
    } else if (summary.warnings > 0) {
        console.log(chalk.yellow.bold('  ⚠️  Code has warnings - consider fixing them.'));
    } else {
        console.log(chalk.green.bold('  ✅ Code quality is acceptable.'));
    }
    console.log();
}

/**
 * Display a single issue
 */
function displayIssue(issue, num, color) {
    const colorFn = chalk[color];

    console.log(`     ${colorFn(`#${num}`)} ${chalk.gray(`Line ${issue.line}:${issue.column}`)}`);
    console.log(`        ${colorFn('→')} ${issue.message}`);
    console.log(`        ${chalk.gray('Rule:')} ${chalk.cyan(issue.rule)}`);

    if (issue.suggestion) {
        console.log(`        ${chalk.green('💡 Fix:')} ${issue.suggestion}`);
    }

    console.log();
}

module.exports = { formatReport };
