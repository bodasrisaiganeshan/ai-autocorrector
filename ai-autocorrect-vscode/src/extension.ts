import * as vscode from 'vscode';
import { AutocorrectAnalyzer } from './analyzer';
import { DiagnosticsManager } from './diagnostics';
import { StatusBarManager } from './statusBar';
import { SuggestionProvider } from './suggestionProvider';

let analyzer: AutocorrectAnalyzer;
let diagnosticsManager: DiagnosticsManager;
let statusBarManager: StatusBarManager;

export function activate(context: vscode.ExtensionContext): void {
    console.log('AI Autocorrect extension activated');

    // Initialize components
    const outputChannel = vscode.window.createOutputChannel('AI Autocorrect');
    analyzer = new AutocorrectAnalyzer(context, outputChannel);
    diagnosticsManager = new DiagnosticsManager();
    statusBarManager = new StatusBarManager();

    // Register analyze file command
    const analyzeFileCmd = vscode.commands.registerCommand(
        'aiAutocorrect.analyzeFile',
        async () => {
            const editor = vscode.window.activeTextEditor;
            if (!editor) {
                vscode.window.showWarningMessage('No active editor');
                return;
            }

            const doc = editor.document;
            if (doc.languageId !== 'c' && doc.languageId !== 'cpp') {
                vscode.window.showWarningMessage('AI Autocorrect works only with C/C++ files');
                return;
            }

            await analyzeDocument(doc);
        }
    );

    // Register clear diagnostics command
    const clearDiagnosticsCmd = vscode.commands.registerCommand(
        'aiAutocorrect.clearDiagnostics',
        () => {
            diagnosticsManager.clear();
            statusBarManager.update(0);
            vscode.window.showInformationMessage('Diagnostics cleared');
        }
    );

    // Auto-analyze on save
    const onSaveSubscription = vscode.workspace.onDidSaveTextDocument(async (doc) => {
        const config = vscode.workspace.getConfiguration('aiAutocorrect');
        const analyzeOnSave = config.get<boolean>('analyzeOnSave', true);

        if (analyzeOnSave && (doc.languageId === 'c' || doc.languageId === 'cpp')) {
            await analyzeDocument(doc);
        }
    });

    // Show status bar for C files
    const onEditorChange = vscode.window.onDidChangeActiveTextEditor((editor) => {
        if (editor?.document.languageId === 'c' || editor?.document.languageId === 'cpp') {
            statusBarManager.show();
        } else {
            statusBarManager.hide();
        }
    });

    // Register Code Action Provider for Quick Fixes
    const suggestionProvider = vscode.languages.registerCodeActionsProvider(
        'c',
        new SuggestionProvider(),
        {
            providedCodeActionKinds: SuggestionProvider.providedCodeActionKinds
        }
    );

    // Initial status bar visibility
    if (vscode.window.activeTextEditor?.document.languageId === 'c' || vscode.window.activeTextEditor?.document.languageId === 'cpp') {
        statusBarManager.show();
    }

    context.subscriptions.push(
        analyzeFileCmd,
        clearDiagnosticsCmd,
        onSaveSubscription,
        onEditorChange,
        diagnosticsManager,
        statusBarManager,
        suggestionProvider
    );
}

async function analyzeDocument(document: vscode.TextDocument): Promise<void> {
    try {
        statusBarManager.showAnalyzing();

        const result = await analyzer.analyze(document.uri.fsPath);

        if (result.success) {
            diagnosticsManager.updateDiagnostics(document, result.issues);
            statusBarManager.update(result.issues.length);

            if (result.summary.critical > 0) {
                vscode.window.showWarningMessage(
                    `AI Autocorrect: Found ${result.summary.critical} critical issue(s)!`
                );
            } else if (result.issues.length === 0) {
                vscode.window.showInformationMessage('AI Autocorrect: No issues found!');
            }
        } else {
            vscode.window.showErrorMessage(`Analysis failed: ${result.error}`);
            statusBarManager.showError();
        }
    } catch (error) {
        const errMsg = error instanceof Error ? error.message : String(error);
        vscode.window.showErrorMessage(`AI Autocorrect error: ${errMsg}`);
        statusBarManager.showError();
    }
}

export function deactivate(): void {
    console.log('AI Autocorrect extension deactivated');
}
