import './StatsCards.css'

function StatsCards({ stats }) {
  return (
    <div className="stats-container">
      <div className="stat-card stat-critical">
        <div className="stat-number">{stats.critical}</div>
        <div className="stat-label">Critical Issues</div>
      </div>
      
      <div className="stat-card stat-warning">
        <div className="stat-number">{stats.warning}</div>
        <div className="stat-label">Warnings</div>
      </div>
      
      <div className="stat-card stat-info">
        <div className="stat-number">{stats.info}</div>
        <div className="stat-label">Info</div>
      </div>
      
      <div className="stat-card stat-total">
        <div className="stat-number">{stats.total}</div>
        <div className="stat-label">Total Issues</div>
      </div>
    </div>
  )
}

export default StatsCards
