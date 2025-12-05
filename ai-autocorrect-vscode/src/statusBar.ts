import * as vscode from 'vscode';

export class StatusBarManager implements vscode.Disposable {
    private statusBarItem: vscode.StatusBarItem;

    constructor() {
        this.statusBarItem = vscode.window.createStatusBarItem(
            vscode.StatusBarAlignment.Right,
            100
        );
        this.statusBarItem.command = 'aiAutocorrect.analyzeFile';
        this.statusBarItem.tooltip = 'Click to analyze current file with AI Autocorrect';
        this.statusBarItem.text = '$(shield) AI Autocorrect';
    }

    public show(): void {
        this.statusBarItem.show();
    }

    public hide(): void {
        this.statusBarItem.hide();
    }

    public update(issueCount: number): void {
        if (issueCount === 0) {
            this.statusBarItem.text = '$(check) No issues';
            this.statusBarItem.backgroundColor = undefined;
            this.statusBarItem.tooltip = 'No issues found - Click to re-analyze';
        } else if (issueCount < 5) {
            this.statusBarItem.text = `$(warning) ${issueCount} issue(s)`;
            this.statusBarItem.backgroundColor = new vscode.ThemeColor('statusBarItem.warningBackground');
            this.statusBarItem.tooltip = `${issueCount} issue(s) found - Click to re-analyze`;
        } else {
            this.statusBarItem.text = `$(error) ${issueCount} issue(s)`;
            this.statusBarItem.backgroundColor = new vscode.ThemeColor('statusBarItem.errorBackground');
            this.statusBarItem.tooltip = `${issueCount} issue(s) found - Click to re-analyze`;
        }
        this.show();
    }

    public showAnalyzing(): void {
        this.statusBarItem.text = '$(sync~spin) Analyzing...';
        this.statusBarItem.backgroundColor = undefined;
        this.statusBarItem.tooltip = 'Analysis in progress...';
        this.show();
    }

    public showError(): void {
        this.statusBarItem.text = '$(x) Error';
        this.statusBarItem.backgroundColor = new vscode.ThemeColor('statusBarItem.errorBackground');
        this.statusBarItem.tooltip = 'Analysis failed - Click to retry';
        this.show();
    }

    public dispose(): void {
        this.statusBarItem.dispose();
    }
}
