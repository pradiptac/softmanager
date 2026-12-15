import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom'
import { AuthProvider } from './auth'
import { RequireAuth } from './RequireAuth'
import { Shell } from './shell/Shell'
import { AccountPage } from './pages/Account'
import { ActivationsPage } from './pages/Activations'
import { AdministratorsPage } from './pages/Administrators'
import { AuditPage } from './pages/Audit'
import { ChannelsPage } from './pages/Channels'
import { CustomersPage } from './pages/Customers'
import { DashboardPage } from './pages/Dashboard'
import { ForgotPasswordPage } from './pages/ForgotPassword'
import { HelpAdminPanelPage } from './pages/HelpAdminPanel'
import { HelpChangelogPage } from './pages/HelpChangelog'
import { HelpHomePage } from './pages/Help'
import { HelpIntegrationPage } from './pages/HelpIntegration'
import { HelpMobilePage } from './pages/HelpMobile'
import { LicensesPage } from './pages/Licenses'
import { LoginPage } from './pages/Login'
import { PlansPage } from './pages/Plans'
import { PlatformsPage } from './pages/Platforms'
import { ProductsPage } from './pages/Products'
import { ReleasesPage } from './pages/Releases'
import { ResetPasswordPage } from './pages/ResetPassword'
import { SdksPage } from './pages/Sdks'
import { SigningKeysPage } from './pages/SigningKeys'
import { SystemDataIoPage } from './pages/SystemDataIo'
import { SystemDiagnosticsPage } from './pages/SystemDiagnostics'
import { SystemServerPage } from './pages/SystemServer'
import { SystemStoragePage } from './pages/SystemStorage'
import { UpdateResultsPage } from './pages/UpdateResults'
import { UploadsPage } from './pages/Uploads'
import './styles.css'

export default function App() {
  return (
    <AuthProvider>
      <BrowserRouter>
        <Routes>
          <Route path="/login" element={<LoginPage />} />
          <Route path="/forgot-password" element={<ForgotPasswordPage />} />
          <Route path="/reset-password" element={<ResetPasswordPage />} />
          <Route
            element={
              <RequireAuth>
                <Shell />
              </RequireAuth>
            }
          >
            <Route index element={<DashboardPage />} />
            <Route path="products" element={<ProductsPage />} />
            <Route path="platforms" element={<PlatformsPage />} />
            <Route path="plans" element={<PlansPage />} />
            <Route path="customers" element={<CustomersPage />} />
            <Route path="licenses" element={<LicensesPage />} />
            <Route path="activations" element={<ActivationsPage />} />
            <Route path="uploads" element={<UploadsPage />} />
            <Route path="channels" element={<ChannelsPage />} />
            <Route path="releases" element={<ReleasesPage />} />
            <Route path="update-results" element={<UpdateResultsPage />} />
            <Route path="signing-keys" element={<SigningKeysPage />} />
            <Route path="sdks" element={<SdksPage />} />
            <Route path="system/server" element={<SystemServerPage />} />
            <Route path="system/storage" element={<SystemStoragePage />} />
            <Route path="system/data-io" element={<SystemDataIoPage />} />
            <Route path="system/diagnostics" element={<SystemDiagnosticsPage />} />
            <Route path="audit" element={<AuditPage />} />
            <Route path="help" element={<HelpHomePage />} />
            <Route path="help/integration" element={<HelpIntegrationPage />} />
            <Route path="help/mobile" element={<HelpMobilePage />} />
            <Route path="help/admin-panel" element={<HelpAdminPanelPage />} />
            <Route path="help/changelog" element={<HelpChangelogPage />} />
            <Route path="account" element={<AccountPage />} />
            <Route path="administrators" element={<AdministratorsPage />} />
          </Route>
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </BrowserRouter>
    </AuthProvider>
  )
}
