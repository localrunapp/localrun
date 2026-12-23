export const MIN_PASSWORD_LENGTH = 8

/** Returns the message key of the first problem, or an empty string. */
export function passwordProblem(password: string, confirmation: string): '' | 'access.tooShort' | 'access.mismatch' {
  if (password.length < MIN_PASSWORD_LENGTH) return 'access.tooShort'
  return password === confirmation ? '' : 'access.mismatch'
}
