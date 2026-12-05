import { useState, type FormEvent } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { AuthCard, buttonClass, Field, inputClass } from '../components/AuthForm'
import { useAuth } from '../context/AuthContext'
import { api } from '../lib/api'

type Errors = Partial<Record<'username' | 'email' | 'password', string>>

export default function Register() {
  const { login } = useAuth()
  const navigate = useNavigate()
  const [username, setUsername] = useState('')
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [errors, setErrors] = useState<Errors>({})
  const [formError, setFormError] = useState('')
  const [submitting, setSubmitting] = useState(false)

  const onSubmit = async (e: FormEvent) => {
    e.preventDefault()
    const next: Errors = {}
    const name = username.trim()
    if (name.length < 3 || name.length > 30) next.username = 'Username must be 3-30 characters'
    else if (!/^[\w-]+$/.test(name)) next.username = 'Username may only contain letters, digits, _ and -'
    if (!email.includes('@')) next.email = 'Enter a valid email'
    if (password.length < 8) next.password = 'Password must be at least 8 characters'
    setErrors(next)
    setFormError('')
    if (Object.keys(next).length) return

    setSubmitting(true)
    try {
      await api.register({ username: name, email: email.trim(), password })
      await login(email.trim(), password)
      navigate('/dashboard', { replace: true })
    } catch (err) {
      setFormError(err instanceof Error ? err.message : 'Registration failed')
    } finally {
      setSubmitting(false)
    }
  }

  return (
    <AuthCard title="Create account">
      <form onSubmit={onSubmit} noValidate className="space-y-4">
        <Field label="Username" error={errors.username}>
          <input className={inputClass} value={username} onChange={(e) => setUsername(e.target.value)} />
        </Field>
        <Field label="Email" error={errors.email}>
          <input type="email" className={inputClass} value={email} onChange={(e) => setEmail(e.target.value)} />
        </Field>
        <Field label="Password" error={errors.password}>
          <input type="password" className={inputClass} value={password} onChange={(e) => setPassword(e.target.value)} />
        </Field>
        {formError && (
          <p role="alert" className="text-sm text-red-600">
            {formError}
          </p>
        )}
        <button type="submit" disabled={submitting} className={buttonClass}>
          Register
        </button>
      </form>
      <p className="text-sm text-neutral-600">
        Already registered?{' '}
        <Link to="/login" className="underline">
          Log in
        </Link>
      </p>
    </AuthCard>
  )
}
