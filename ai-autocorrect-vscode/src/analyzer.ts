import * as vscode from 'vscode';
import * as cp from 'child_process';
import * as path from 'path';
import * as fs from 'fs';

export interface Issue {
    line: number;
    column: number;
    severity: 'critical' | 'warning' | 'info';
    rule: string;
    message: string;
    suggestion: string;
    confidence: number;
}

export interface AnalysisSummary {
    total: number;
    critical: number;
    warnings: number;
    info: number;
}

export interface AnalysisResult {
    success: boolean;
    issues: Issue[];
    summary: AnalysisSummary;
    error?: string;
}

export class AutocorrectAnalyzer {
    private executablePath: string | null = null;
    private context: vscode.ExtensionContext;
    private outputChannel: vscode.OutputChannel;

    constructor(context: vscode.ExtensionContext, outputChannel: vscode.OutputChannel) {
        this.context = context;
        this.outputChannel = outputChannel;
        this.findExecutable();
    }

    private log(message: string): void {
        console.log(message);
        this.outputChannel.appendLine(`[${new Date().toLocaleTimeString()}] ${message}`);
    }

    private findExecutable(): void {
        // Check user configuration first
        const config = vscode.workspace.getConfiguration('aiAutocorrect');
        const configPath = config.get<string>('executablePath');

        if (configPath && fs.existsSync(configPath)) {
            this.executablePath = configPath;
            this.log(`Using configured executable: ${configPath}`);
            return;
        }

        // Look in workspace folders
        const workspaceFolders = vscode.workspace.workspaceFolders;
        if (workspaceFolders) {
            const searchPaths = [
                'ai-autocorrect/target/release/autocorrect.exe',
                'ai-autocorrect/target/debug/autocorrect.exe',
                '../ai-autocorrect/target/release/autocorrect.exe',
                '../ai-autocorrect/target/debug/autocorrect.exe',
                '../target/release/autocorrect.exe',
            ];

            for (const folder of workspaceFolders) {
                for (const searchPath of searchPaths) {
                    const fullPath = path.join(folder.uri.fsPath, searchPath);
                    if (fs.existsSync(fullPath)) {
                        this.executablePath = fullPath;
                        this.log(`Found executable at: ${fullPath}`);
                        return;
                    }
                }
            }
        }

        // Try extension's bundled path
        const bundledPath = path.join(this.context.extensionPath, 'bin', 'autocorrect.exe');
        if (fs.existsSync(bundledPath)) {
            this.executablePath = bundledPath;
            this.log(`Using bundled executable: ${bundledPath}`);
            return;
        }

        this.log('Autocorrect executable not found');
    }

    public async analyze(filePath: string): Promise<AnalysisResult> {
        this.log(`Analyzing file: ${filePath}`);

        if (!this.executablePath) {
            this.findExecutable(); // Try again
            if (!this.executablePath) {
                return {
                    success: false,
                    issues: [],
                    summary: { total: 0, critical: 0, warnings: 0, info: 0 },
                    error: 'Autocorrect executable not found. Please set aiAutocorrect.executablePath in settings.'
                };
            }
        }

        return new Promise((resolve) => {
            const args = ['analyze', filePath, '--json'];
            this.log(`Running: ${this.executablePath} ${args.join(' ')}`);

            const proc = cp.spawn(this.executablePath!, args, {
                cwd: path.dirname(filePath),
                timeout: 30000
            });

            let stdout = '';
            let stderr = '';

            proc.stdout.on('data', (data: Buffer) => {
                stdout += data.toString();
            });

            proc.stderr.on('data', (data: Buffer) => {
                stderr += data.toString();
            });

            proc.on('close', (code) => {
                if (code !== 0 && !stdout.includes('{')) {
                    resolve({
                        success: false,
                        issues: [],
                        summary: { total: 0, critical: 0, warnings: 0, info: 0 },
                        error: stderr || `Process exited with code ${code}`
                    });
                    return;
                }

                try {
                    // Try to extract JSON from output
                    const jsonMatch = stdout.match(/\{[\s\S]*\}/);
                    if (jsonMatch) {
                        const data = JSON.parse(jsonMatch[0]);
                        resolve({
                            success: true,
                            issues: data.issues || [],
                            summary: data.summary || { total: 0, critical: 0, warnings: 0, info: 0 }
                        });
                    } else {
                        // Fallback: parse text output
                        resolve(this.parseTextOutput(stdout));
                    }
                } catch (parseError) {
                    resolve(this.parseTextOutput(stdout));
                }
            });

            proc.on('error', (error) => {
                resolve({
                    success: false,
                    issues: [],
                    summary: { total: 0, critical: 0, warnings: 0, info: 0 },
                    error: error.message
                });
            });
        });
    }

    private parseTextOutput(output: string): AnalysisResult {
        // Parse the colored text output as a fallback
        const issues: Issue[] = [];

        // Look for issue patterns in text output
        const lines = output.split('\n');
        for (let i = 0; i < lines.length; i++) {
            const line = lines[i];

            // Match pattern like: "[Critical] Issue #1 Line 14:5"
            const issueMatch = line.match(/\[(Critical|Warning|Info)\]\s*Issue\s*#\d+\s*Line\s*(\d+):(\d+)/i);
            if (issueMatch) {
                const severity = issueMatch[1].toLowerCase() as 'critical' | 'warning' | 'info';
                const issueLine = parseInt(issueMatch[2]);
                const issueColumn = parseInt(issueMatch[3]);

                // Get message from next lines
                let message = '';
                let rule = '';
                let suggestion = '';

                for (let j = i + 1; j < Math.min(i + 6, lines.length); j++) {
                    const nextLine = lines[j].trim();
                    if (nextLine.startsWith('Rule:')) {
                        rule = nextLine.replace('Rule:', '').trim();
                    } else if (nextLine.startsWith('Suggestion:')) {
                        suggestion = nextLine.replace('Suggestion:', '').trim();
                    } else if (!nextLine.startsWith('[') && nextLine.length > 0 && !message) {
                        message = nextLine;
                    }
                }

                issues.push({
                    line: issueLine,
                    column: issueColumn,
                    severity,
                    rule,
                    message: message || 'Issue detected',
                    suggestion: suggestion || '',
                    confidence: 90
                });
            }
        }

        // Count by severity
        const critical = issues.filter(i => i.severity === 'critical').length;
        const warnings = issues.filter(i => i.severity === 'warning').length;
        const info = issues.filter(i => i.severity === 'info').length;

        return {
            success: true,
            issues,
            summary: {
                total: issues.length,
                critical,
                warnings,
                info
            }
        };
    }
}
