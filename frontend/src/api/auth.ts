import axios from 'axios'
import type {
  ApiResponse,
  CallbackResponse,
  MfaEnrollResponse,
  TokenResponse,
  UserInfo,
} from '@/types/auth'

const api = axios.create({ baseURL: '/api' })

// Attach access token to every request
api.interceptors.request.use((config) => {
  const token = localStorage.getItem('access_token')
  if (token) config.headers.Authorization = `Bearer ${token}`
  return config
})

export async function getWorkosLoginUrl(): Promise<string> {
  const res = await api.get<ApiResponse<{ authorization_url: string }>>('/auth/workos/login')
  return res.data.data.authorization_url
}

export async function handleWorkosCallback(code: string, state?: string): Promise<CallbackResponse> {
  const params = new URLSearchParams({ code })
  if (state) params.set('state', state)
  const res = await api.get<ApiResponse<CallbackResponse>>(`/auth/workos/callback?${params}`)
  return res.data.data
}

export async function verifyMfa(session_id: string, code: string): Promise<TokenResponse> {
  const res = await api.post<ApiResponse<TokenResponse>>('/auth/mfa/verify', { session_id, code })
  return res.data.data
}

export async function getMe(): Promise<UserInfo> {
  const res = await api.get<ApiResponse<UserInfo>>('/auth/me')
  return res.data.data
}

export async function logout(refresh_token: string): Promise<void> {
  await api.post('/auth/logout', { refresh_token })
}

export async function enrollMfa(): Promise<MfaEnrollResponse> {
  const res = await api.post<ApiResponse<MfaEnrollResponse>>('/auth/mfa/enroll')
  return res.data.data
}

export async function verifyMfaEnroll(code: string): Promise<void> {
  await api.post('/auth/mfa/verify-enroll', { code })
}

export async function refreshToken(refresh_token: string): Promise<TokenResponse> {
  const res = await api.post<ApiResponse<TokenResponse>>('/auth/refresh', { refresh_token })
  return res.data.data
}
