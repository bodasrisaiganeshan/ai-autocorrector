import * as vscode from 'vscode';
import type { Issue } from './analyzer';

export class DiagnosticsManager implements vscode.Disposable {
    private diagnosticCollection: vscode.DiagnosticCollection;

    constructor() {
        this.diagnosticCollection = vscode.languages.createDiagnosticCollection('aiAutocorrect');
    }

    public updateDiagnostics(document: vscode.TextDocument, issues: Issue[]): void {
        const diagnostics: vscode.Diagnostic[] = issues.map(issue =>
            this.createDiagnostic(document, issue)
        );
        this.diagnosticCollection.set(document.uri, diagnostics);
    }

    public clear(): void {
        this.diagnosticCollection.clear();
    }

    private createDiagnostic(document: vscode.TextDocument, issue: Issue): vscode.Diagnostic {
        // Convert to 0-indexed
        const line = Math.max(0, issue.line - 1);
        const column = Math.max(0, issue.column - 1);

        // Get the actual line text if available
        let endColumn = column + 50;
        if (line < document.lineCount) {
            const lineText = document.lineAt(line).text;
            endColumn = Math.min(endColumn, lineText.length);
        }

        const range = new vscode.Range(
            new vscode.Position(line, column),
            new vscode.Position(line, endColumn)
        );

        const severity = this.toVSCodeSeverity(issue.severity);
        const message = this.formatMessage(issue);

        const diagnostic = new vscode.Diagnostic(range, message, severity);
        diagnostic.source = 'AI Autocorrect';
        diagnostic.code = issue.rule;

        return diagnostic;
    }

    private toVSCodeSeverity(severity: string): vscode.DiagnosticSeverity {
        switch (severity.toLowerCase()) {
            case 'critical':
                return vscode.DiagnosticSeverity.Error;
            case 'warning':
                return vscode.DiagnosticSeverity.Warning;
            case 'info':
                return vscode.DiagnosticSeverity.Information;
            default:
                return vscode.DiagnosticSeverity.Hint;
        }
    }

    private formatMessage(issue: Issue): string {
        let message = issue.message;

        if (issue.suggestion) {
            message += `\n\n💡 Fix: ${issue.suggestion}`;
        }

        if (issue.confidence > 0) {
            message += `\n\n📊 Confidence: ${issue.confidence}%`;
        }

        return message;
    }

    public dispose(): void {
        this.diagnosticCollection.dispose();
    }
}
