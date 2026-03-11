export interface TokenResponse {
  access_token: string
  refresh_token: string
  token_type: string
  expires_in: number
}

export interface MfaRequiredResponse {
  mfa_required: true
  session_id: string
}

export type CallbackResponse = TokenResponse | MfaRequiredResponse

export interface UserInfo {
  id: string
  email: string
  first_name: string
  last_name: string
  role: string
  mfa_enabled: boolean
}

export interface MfaEnrollResponse {
  otpauth_uri: string
  secret: string
}

export interface ApiResponse<T> {
  success: boolean
  message: string
  data: T
}
