#!/usr/bin/env node

const { program } = require('commander');
const chalk = require('chalk');
const ora = require('ora');
const { analyzeFile } = require('./analyzer');
const { formatReport } = require('./reporter');

// ASCII Banner
const banner = `
${chalk.cyan('╔═══════════════════════════════════════════════════════════╗')}
${chalk.cyan('║')}  ${chalk.bold.white('AI Autocorrect')} - ${chalk.gray('C Code Analyzer')}                        ${chalk.cyan('║')}
${chalk.cyan('║')}  ${chalk.green('✓')} Real-time error detection                              ${chalk.cyan('║')}
${chalk.cyan('║')}  ${chalk.green('✓')} CERT-C & MISRA-C compliance                            ${chalk.cyan('║')}
${chalk.cyan('║')}  ${chalk.green('✓')} Powered by clang-tidy & cppcheck                       ${chalk.cyan('║')}
${chalk.cyan('╚═══════════════════════════════════════════════════════════╝')}
`;

program
    .name('autocorrect')
    .description('AI-powered C code analyzer with error detection')
    .version('1.0.0');

program
    .command('analyze <file>')
    .description('Analyze a C source file for errors and issues')
    .option('-j, --json', 'Output results as JSON')
    .option('-v, --verbose', 'Show detailed output')
    .option('--fix', 'Show fix suggestions')
    .action(async (file, options) => {
        if (!options.json) {
            console.log(banner);
        }

        const spinner = ora('Analyzing file...').start();

        try {
            const result = await analyzeFile(file, options);
            spinner.stop();

            if (options.json) {
                console.log(JSON.stringify(result, null, 2));
            } else {
                formatReport(result, options);
            }

            // Exit with error code if critical issues found
            if (result.summary.critical > 0) {
                process.exit(1);
            }
        } catch (error) {
            spinner.fail(chalk.red(`Error: ${error.message}`));
            process.exit(1);
        }
    });

program
    .command('check <file>')
    .description('Quick check - returns exit code based on issues')
    .action(async (file) => {
        try {
            const result = await analyzeFile(file, { quiet: true });
            if (result.summary.total > 0) {
                console.log(chalk.yellow(`Found ${result.summary.total} issue(s)`));
                process.exit(1);
            } else {
                console.log(chalk.green('✓ No issues found'));
                process.exit(0);
            }
        } catch (error) {
            console.error(chalk.red(`Error: ${error.message}`));
            process.exit(1);
        }
    });

program
    .command('version')
    .description('Show version information')
    .action(() => {
        console.log(banner);
        console.log(chalk.white('  Version: 1.0.0'));
        console.log(chalk.white('  Node.js: ' + process.version));
        console.log();
    });

// Parse arguments
program.parse();

// Show help if no command provided
if (!process.argv.slice(2).length) {
    console.log(banner);
    program.outputHelp();
}
