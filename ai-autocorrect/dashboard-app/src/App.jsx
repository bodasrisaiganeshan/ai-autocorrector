import { useState, useEffect } from 'react'
import './App.css'
import CodeEditor from './components/CodeEditor'
import IssuesList from './components/IssuesList'
import StatsCards from './components/StatsCards'
import ConnectionStatus from './components/ConnectionStatus'

const API_URL = 'http://localhost:3030/api'
const WS_URL = 'ws://localhost:3030/ws'

function App() {
  const [code, setCode] = useState(`// Paste your C code here
#include <stdio.h>

int main() {
    char buffer[100];
    gets(buffer);  // This will be flagged as unsafe!
    return 0;
}`)
  const [diagnostics, setDiagnostics] = useState([])
  const [isAnalyzing, setIsAnalyzing] = useState(false)
  const [wsConnected, setWsConnected] = useState(false)
  const [ws, setWs] = useState(null)

  // WebSocket connection
  useEffect(() => {
    connectWebSocket()
    
    return () => {
      if (ws) {
        ws.close()
      }
    }
  }, [])

  const connectWebSocket = () => {
    const websocket = new WebSocket(WS_URL)

    websocket.onopen = () => {
      console.log('WebSocket connected')
      setWsConnected(true)
    }

    websocket.onmessage = (event) => {
      const data = JSON.parse(event.data)
      console.log('Received:', data)

      if (data.type === 'diagnostics') {
        setDiagnostics(data.data.diagnostics || [])
        setIsAnalyzing(false)
      } else if (data.type === 'connected') {
        console.log('Server version:', data.data.version)
      }
    }

    websocket.onerror = (error) => {
      console.error('WebSocket error:', error)
      setWsConnected(false)
    }

    websocket.onclose = () => {
      console.log('WebSocket disconnected')
      setWsConnected(false)
      // Reconnect after 3 seconds
      setTimeout(connectWebSocket, 3000)
    }

    setWs(websocket)
  }

  const analyzeCode = async () => {
    if (!code.trim()) {
      alert('Please enter some C code to analyze')
      return
    }

    setIsAnalyzing(true)
    setDiagnostics([])

    try {
      const response = await fetch(`${API_URL}/analyze`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          filename: 'code.c',
          content: code
        })
      })

      const data = await response.json()

      if (data.success) {
        setDiagnostics(data.diagnostics)
      } else {
        alert(`Analysis failed: ${data.message}`)
      }
    } catch (error) {
      console.error('Analysis error:', error)
      alert('Failed to connect to server. Make sure the server is running:\ncargo run -- server')
    } finally {
      setIsAnalyzing(false)
    }
  }

  const clearCode = () => {
    setCode('')
    setDiagnostics([])
  }

  // Calculate stats
  const stats = {
    critical: diagnostics.filter(d => d.severity === 'Critical').length,
    warning: diagnostics.filter(d => d.severity === 'Warning').length,
    info: diagnostics.filter(d => d.severity === 'Info').length,
    total: diagnostics.length
  }

  return (
    <div className="app">
      <div className="container">
        <header className="header">
          <h1>🚀 AI-Autocorrect Dashboard</h1>
          <p>Real-time C Code Analysis & Auto-Fix</p>
        </header>

        <ConnectionStatus connected={wsConnected} />
        
        <StatsCards stats={stats} />

        <div className="dashboard">
          <CodeEditor 
            code={code}
            setCode={setCode}
            onAnalyze={analyzeCode}
            onClear={clearCode}
            isAnalyzing={isAnalyzing}
          />

          <IssuesList 
            diagnostics={diagnostics}
            isAnalyzing={isAnalyzing}
          />
        </div>
      </div>
    </div>
  )
}

export default App
