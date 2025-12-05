import * as vscode from 'vscode';

export class SuggestionProvider implements vscode.CodeActionProvider {
    public static readonly providedCodeActionKinds = [
        vscode.CodeActionKind.QuickFix
    ];

    public provideCodeActions(
        document: vscode.TextDocument,
        range: vscode.Range | vscode.Selection,
        context: vscode.CodeActionContext
    ): vscode.CodeAction[] {
        const actions: vscode.CodeAction[] = [];

        for (const diagnostic of context.diagnostics) {
            if (diagnostic.source !== 'AI Autocorrect') {
                continue;
            }

            // Extract suggestion from message
            // Format: "... \n\n💡 Fix: <suggestion> ..."
            const match = diagnostic.message.match(/💡 Fix: (.*)(\n|$)/);
            if (match) {
                const suggestion = match[1].trim();
                const action = this.createFixVariableAction(document, diagnostic, suggestion);
                actions.push(action);
            }
        }

        return actions;
    }

    private createFixVariableAction(
        document: vscode.TextDocument,
        diagnostic: vscode.Diagnostic,
        suggestion: string
    ): vscode.CodeAction {
        const action = new vscode.CodeAction(`AI Suggestion: ${suggestion}`, vscode.CodeActionKind.QuickFix);

        // Create an edit that inserts the suggestion as a comment
        const line = document.lineAt(diagnostic.range.start.line);
        const indentation = line.text.substring(0, line.firstNonWhitespaceCharacterIndex);
        const comment = `${indentation}// AI Suggestion: ${suggestion}\n`;

        action.edit = new vscode.WorkspaceEdit();
        action.edit.insert(document.uri, line.range.start, comment);

        action.diagnostics = [diagnostic];
        action.isPreferred = true;

        return action;
    }
}
