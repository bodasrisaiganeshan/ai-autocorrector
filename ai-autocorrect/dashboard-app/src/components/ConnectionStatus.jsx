import './ConnectionStatus.css'

function ConnectionStatus({ connected }) {
  return (
    <div className={`connection-status ${connected ? 'connected' : 'disconnected'}`}>
      <span className="status-dot"></span>
      {connected ? '✓ Connected to server' : '✗ Disconnected from server'}
      {!connected && <span className="reconnecting"> (reconnecting...)</span>}
    </div>
  )
}

export default ConnectionStatus
