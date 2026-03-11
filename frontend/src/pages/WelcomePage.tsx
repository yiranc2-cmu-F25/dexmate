import { useQuery } from '@tanstack/react-query'
import { useNavigate } from 'react-router-dom'
import { getMe, logout as apiLogout } from '@/api/auth'
import { useAuthStore } from '@/store/authStore'

const ROLE_BADGE: Record<string, string> = {
  admin: 'bg-red-500/15 text-red-400 border-red-500/30',
  moderator: 'bg-amber-500/15 text-amber-400 border-amber-500/30',
  member: 'bg-emerald-500/15 text-emerald-400 border-emerald-500/30',
}

export default function WelcomePage() {
  const navigate = useNavigate()
  const { logout, refreshToken } = useAuthStore()

  const { data: user, isLoading, isError } = useQuery({
    queryKey: ['me'],
    queryFn: getMe,
    retry: 1,
  })

  async function handleLogout() {
    if (refreshToken) {
      try { await apiLogout(refreshToken) } catch { /* best effort */ }
    }
    logout()
    navigate('/login', { replace: true })
  }

  if (isLoading) {
    return (
      <div className="min-h-screen bg-slate-900 flex items-center justify-center">
        <svg className="animate-spin w-10 h-10 text-indigo-500" fill="none" viewBox="0 0 24 24">
          <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" />
          <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z" />
        </svg>
      </div>
    )
  }

  if (isError) {
    return (
      <div className="min-h-screen bg-slate-900 flex flex-col items-center justify-center gap-4">
        <p className="text-slate-400">Session expired. Please sign in again.</p>
        <button
          onClick={() => { logout(); navigate('/login', { replace: true }) }}
          className="px-4 py-2 bg-indigo-600 hover:bg-indigo-500 text-white rounded-lg text-sm transition-colors"
        >
          Back to sign in
        </button>
      </div>
    )
  }

  const displayName = user ? `${user.first_name} ${user.last_name}`.trim() || user.email : ''
  const initials = user
    ? (user.first_name?.[0] ?? '') + (user.last_name?.[0] ?? user.email[0])
    : '?'

  const modules = [
    { icon: '💬', label: 'Forum', desc: 'Discussions & Q&A', href: '/forum' },
    { icon: '📖', label: 'Wiki', desc: 'Documentation hub', href: '/wiki' },
    { icon: '📦', label: 'Software Hub', desc: 'Package registry', href: '/software' },
    { icon: '🤖', label: 'Robots', desc: 'Device management', href: '/robots' },
    { icon: '👥', label: 'Groups', desc: 'Team collaboration', href: '/groups' },
    { icon: '🔔', label: 'Notifications', desc: 'Activity feed', href: '/notifications' },
  ]

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-900 via-slate-900 to-slate-800">
      {/* Navbar */}
      <header className="border-b border-slate-700/50 bg-slate-900/80 backdrop-blur-sm sticky top-0 z-10">
        <div className="max-w-6xl mx-auto px-6 h-16 flex items-center justify-between">
          <div className="flex items-center gap-3">
            <div className="w-8 h-8 bg-indigo-600 rounded-lg flex items-center justify-center shadow shadow-indigo-500/30">
              <svg className="w-5 h-5 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5}
                  d="M9.75 3.104v5.714a2.25 2.25 0 01-.659 1.591L5 14.5M9.75 3.104c-.251.023-.501.05-.75.082m.75-.082a24.301 24.301 0 014.5 0m0 0v5.714c0 .597.237 1.17.659 1.591L19.8 15.3M14.25 3.104c.251.023.501.05.75.082M19.8 15.3l-1.57.393A9.065 9.065 0 0112 15a9.065 9.065 0 00-6.23-.693L5 14.5m14.8.8l1.402 1.402c1.232 1.232.65 3.318-1.067 3.611A48.309 48.309 0 0112 21c-2.773 0-5.491-.235-8.135-.687-1.718-.293-2.3-2.379-1.067-3.61L5 14.5" />
              </svg>
            </div>
            <span className="font-bold text-white text-lg tracking-tight">DexMate</span>
          </div>

          <div className="flex items-center gap-4">
            {user && (
              <div className="flex items-center gap-3">
                <span className="hidden sm:block text-sm text-slate-400">{user.email}</span>
                <div className="w-8 h-8 bg-indigo-600 rounded-full flex items-center justify-center text-white text-sm font-semibold uppercase">
                  {initials}
                </div>
              </div>
            )}
            <button
              onClick={handleLogout}
              className="flex items-center gap-1.5 text-sm text-slate-400 hover:text-white transition-colors px-3 py-1.5 rounded-lg hover:bg-slate-700/50"
            >
              <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                  d="M15.75 9V5.25A2.25 2.25 0 0013.5 3h-6a2.25 2.25 0 00-2.25 2.25v13.5A2.25 2.25 0 007.5 21h6a2.25 2.25 0 002.25-2.25V15M12 9l-3 3m0 0l3 3m-3-3h12.75" />
              </svg>
              Sign out
            </button>
          </div>
        </div>
      </header>

      <main className="max-w-6xl mx-auto px-6 py-12">
        {/* Welcome hero */}
        <div className="mb-12">
          <div className="flex items-center gap-2 mb-3">
            <div className={`inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium border ${ROLE_BADGE[user?.role ?? 'member'] ?? ROLE_BADGE.member}`}>
              {user?.role ?? 'member'}
            </div>
            {user?.mfa_enabled && (
              <div className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-xs font-medium bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
                <svg className="w-3 h-3" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                    d="M9 12.75L11.25 15 15 9.75m-3-7.036A11.959 11.959 0 013.598 6 11.99 11.99 0 003 9.749c0 5.592 3.824 10.29 9 11.623 5.176-1.332 9-6.03 9-11.622 0-1.31-.21-2.571-.598-3.751h-.152c-3.196 0-6.1-1.248-8.25-3.285z" />
                </svg>
                MFA enabled
              </div>
            )}
          </div>
          <h2 className="text-4xl font-bold text-white mb-2">
            Welcome back, {user?.first_name || 'there'} 👋
          </h2>
          <p className="text-slate-400 text-lg">
            You're signed in as <span className="text-slate-300">{displayName}</span>. What would you like to do today?
          </p>
        </div>

        {/* Stats row */}
        <div className="grid grid-cols-2 sm:grid-cols-4 gap-4 mb-12">
          {[
            { label: 'Forum Posts', value: '—', icon: '💬' },
            { label: 'Wiki Pages', value: '—', icon: '📖' },
            { label: 'Packages', value: '—', icon: '📦' },
            { label: 'Robots Online', value: '—', icon: '🤖' },
          ].map((s) => (
            <div key={s.label} className="bg-slate-800/50 border border-slate-700/50 rounded-xl p-4">
              <div className="text-2xl mb-2">{s.icon}</div>
              <div className="text-2xl font-bold text-white">{s.value}</div>
              <div className="text-xs text-slate-500 mt-0.5">{s.label}</div>
            </div>
          ))}
        </div>

        {/* Module grid */}
        <h3 className="text-sm font-semibold text-slate-400 uppercase tracking-wider mb-4">Modules</h3>
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
          {modules.map((m) => (
            <button
              key={m.href}
              onClick={() => navigate(m.href)}
              className="group text-left bg-slate-800/40 hover:bg-slate-800/80 border border-slate-700/50 hover:border-indigo-500/40 rounded-xl p-5 transition-all duration-200 hover:shadow-lg hover:shadow-indigo-500/5"
            >
              <div className="text-3xl mb-3">{m.icon}</div>
              <div className="font-semibold text-white group-hover:text-indigo-300 transition-colors">{m.label}</div>
              <div className="text-sm text-slate-500 mt-0.5">{m.desc}</div>
              <div className="mt-3 flex items-center gap-1 text-xs text-slate-600 group-hover:text-indigo-400 transition-colors">
                Open
                <svg className="w-3 h-3 translate-x-0 group-hover:translate-x-0.5 transition-transform" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13.5 4.5L21 12m0 0l-7.5 7.5M21 12H3" />
                </svg>
              </div>
            </button>
          ))}
        </div>
      </main>
    </div>
  )
}
