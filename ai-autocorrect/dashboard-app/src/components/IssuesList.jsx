import './IssuesList.css'

function IssuesList({ diagnostics, isAnalyzing }) {
  if (isAnalyzing) {
    return (
      <div className="card issues-card">
        <h2>⚠️ Issues Found</h2>
        <div className="loading">
          <div className="spinner"></div>
          <p>Analyzing code...</p>
        </div>
      </div>
    )
  }

  if (!diagnostics || diagnostics.length === 0) {
    return (
      <div className="card issues-card">
        <h2>⚠️ Issues Found</h2>
        <div className="empty-state">
          <div className="empty-icon">✅</div>
          <h3>No issues found!</h3>
          <p>Your code looks good, or paste some code to analyze</p>
        </div>
      </div>
    )
  }

  // Sort by severity
  const sortedDiagnostics = [...diagnostics].sort((a, b) => {
    const severityOrder = { 'Critical': 0, 'Unsafe': 1, 'Warning': 2, 'Info': 3 }
    return (severityOrder[a.severity] || 4) - (severityOrder[b.severity] || 4) || a.line - b.line
  })

  return (
    <div className="card issues-card">
      <h2>⚠️ Issues Found ({diagnostics.length})</h2>
      <div className="issues-list">
        {sortedDiagnostics.map((issue, index) => (
          <IssueItem key={index} issue={issue} index={index} />
        ))}
      </div>
    </div>
  )
}

function IssueItem({ issue, index }) {
  const severityClass = issue.severity.toLowerCase()

  return (
    <div className={`issue-item issue-${severityClass}`}>
      <div className="issue-header">
        <span className={`issue-badge badge-${severityClass}`}>
          {issue.severity}
        </span>
        <span className="issue-location">
          Line {issue.line}:{issue.column}
        </span>
      </div>
      
      <div className="issue-message">
        {issue.message}
      </div>
      
      <div className="issue-meta">
        <span className="issue-rule">
          {issue.rule_id}
        </span>
        <span className={`issue-confidence ${issue.confidence >= 90 ? 'high' : issue.confidence >= 70 ? 'medium' : 'low'}`}>
          {issue.confidence}% confidence
        </span>
      </div>

      {issue.fix_suggestion && (
        <div className="issue-fix">
          <strong>💡 Fix:</strong> {issue.fix_suggestion}
        </div>
      )}
    </div>
  )
}

export default IssuesList
