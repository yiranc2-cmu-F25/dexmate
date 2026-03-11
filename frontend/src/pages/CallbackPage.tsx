import { useEffect, useRef } from 'react'
import { useNavigate, useSearchParams } from 'react-router-dom'
import { handleWorkosCallback } from '@/api/auth'
import { useAuthStore } from '@/store/authStore'

function isMfaRequired(res: unknown): res is { mfa_required: true; session_id: string } {
  return typeof res === 'object' && res !== null && 'mfa_required' in res
}

export default function CallbackPage() {
  const [params] = useSearchParams()
  const navigate = useNavigate()
  const { setTokens, setMfaSession } = useAuthStore()
  const ran = useRef(false)

  useEffect(() => {
    if (ran.current) return
    ran.current = true

    const code = params.get('code')
    const state = params.get('state') ?? undefined

    if (!code) {
      navigate('/login?error=missing_code', { replace: true })
      return
    }

    handleWorkosCallback(code, state)
      .then((res) => {
        if (isMfaRequired(res)) {
          setMfaSession(res.session_id)
          navigate('/mfa', { replace: true })
        } else {
          setTokens(res.access_token, res.refresh_token)
          navigate('/welcome', { replace: true })
        }
      })
      .catch(() => {
        navigate('/login?error=callback_failed', { replace: true })
      })
  }, []) // eslint-disable-line react-hooks/exhaustive-deps

  return (
    <div className="min-h-screen bg-slate-900 flex flex-col items-center justify-center gap-4">
      <svg className="animate-spin w-10 h-10 text-indigo-500" fill="none" viewBox="0 0 24 24">
        <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" />
        <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z" />
      </svg>
      <p className="text-slate-400 text-sm">Completing sign-in…</p>
    </div>
  )
}
