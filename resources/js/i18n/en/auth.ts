import type { auth as idAuth } from '../id/auth';

export const auth: Record<keyof typeof idAuth, string> = {
    'auth.login.title': 'Log in',
    'auth.register.title': 'Register',
    'auth.login.subtitle': 'Log in to your account to continue.',
    'auth.register.subtitle': 'Create a new account. It only takes a minute.',
    'auth.field.name': 'Name',
    'auth.field.email': 'Email',
    'auth.field.password': 'Password',
    'auth.field.password_confirmation': 'Confirm password',
    'auth.field.password_hint': 'At least 8 characters.',
    'auth.field.remember': 'Remember me',
    'auth.login.submit': 'Log in',
    'auth.register.submit': 'Create account',
    'auth.login.no_account': "Don't have an account?",
    'auth.login.register_link': 'Register',
    'auth.register.has_account': 'Already have an account?',
    'auth.register.login_link': 'Log in',
    'auth.back_home': 'Back to home',
    'error.credentials': 'The email or password is incorrect.',
    'error.throttled': 'Too many login attempts. Please try again in a minute.',
    'toast.registered': 'Registration successful. Welcome!',
};
