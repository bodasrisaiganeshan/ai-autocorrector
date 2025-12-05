import './CodeEditor.css'

function CodeEditor({ code, setCode, onAnalyze, onClear, isAnalyzing }) {
  return (
    <div className="card editor-card">
      <h2>📝 C Code Editor</h2>
      <textarea
        className="code-editor"
        value={code}
        onChange={(e) => setCode(e.target.value)}
        placeholder="Paste your C code here..."
        spellCheck={false}
      />
      <div className="editor-buttons">
        <button 
          className="btn btn-primary" 
          onClick={onAnalyze}
          disabled={isAnalyzing}
        >
          {isAnalyzing ? '🔄 Analyzing...' : '🔍 Analyze Code'}
        </button>
        <button 
          className="btn btn-secondary" 
          onClick={onClear}
          disabled={isAnalyzing}
        >
          Clear
        </button>
      </div>
    </div>
  )
}

export default CodeEditor
