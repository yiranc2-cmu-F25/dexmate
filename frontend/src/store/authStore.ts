import { create } from 'zustand'
import type { UserInfo } from '@/types/auth'

interface AuthState {
  user: UserInfo | null
  accessToken: string | null
  refreshToken: string | null
  // Pending MFA session after WorkOS callback
  mfaSessionId: string | null

  setTokens: (access: string, refresh: string) => void
  setUser: (user: UserInfo) => void
  setMfaSession: (sessionId: string) => void
  clearMfaSession: () => void
  logout: () => void
  isAuthenticated: () => boolean
}

export const useAuthStore = create<AuthState>((set, get) => ({
  user: null,
  accessToken: localStorage.getItem('access_token'),
  refreshToken: localStorage.getItem('refresh_token'),
  mfaSessionId: null,

  setTokens(access, refresh) {
    localStorage.setItem('access_token', access)
    localStorage.setItem('refresh_token', refresh)
    set({ accessToken: access, refreshToken: refresh })
  },

  setUser(user) {
    set({ user })
  },

  setMfaSession(sessionId) {
    set({ mfaSessionId: sessionId })
  },

  clearMfaSession() {
    set({ mfaSessionId: null })
  },

  logout() {
    localStorage.removeItem('access_token')
    localStorage.removeItem('refresh_token')
    set({ user: null, accessToken: null, refreshToken: null, mfaSessionId: null })
  },

  isAuthenticated() {
    return !!get().accessToken
  },
}))
