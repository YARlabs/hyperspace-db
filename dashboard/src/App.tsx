import { Routes, Route, Navigate } from "react-router-dom"
import { DashboardLayout } from "./layouts/DashboardLayout"
import { AuthProvider, RequireAuth } from "./hooks/use-auth"
import { AuthPage } from "./pages/AuthPage"
import { OverviewPage } from "./pages/OverviewPage"
import { CollectionsPage } from "./pages/CollectionsPage"
import { DataExplorerPage } from "./pages/DataExplorerPage"
import { GraphExplorerPage } from "./pages/GraphExplorerPage"
import { NodesPage } from "./pages/NodesPage"
import { SettingsPage } from "./pages/SettingsPage"
import { ImportExportPage } from "./pages/ImportExportPage"
import { TrajectoryPage } from "./pages/TrajectoryPage"
import { AgentSkillsPage } from "./pages/AgentSkillsPage"
import { PluginsPage } from "./pages/PluginsPage"

function App() {
  return (
    <AuthProvider>
      <Routes>
        <Route path="/login" element={<AuthPage />} />

        <Route element={
          <RequireAuth>
            <DashboardLayout />
          </RequireAuth>
        }>
          <Route path="/" element={<OverviewPage />} />
          <Route path="/collections" element={<CollectionsPage />} />
          <Route path="/nodes" element={<NodesPage />} />
          <Route path="/explorer" element={<DataExplorerPage />} />
          <Route path="/graph" element={<GraphExplorerPage />} />
          <Route path="/plugins" element={<PluginsPage />} />
          <Route path="/settings" element={<SettingsPage />} />
          <Route path="/import-export" element={<ImportExportPage />} />
          <Route path="/trajectory" element={<TrajectoryPage />} />
          <Route path="/agent-skills" element={<AgentSkillsPage />} />
        </Route>

        <Route path="*" element={<Navigate to="/" replace />} />
      </Routes>
    </AuthProvider>
  )
}

export default App
