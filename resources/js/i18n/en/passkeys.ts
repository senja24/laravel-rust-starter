import type { passkeys as idPasskeys } from '../id/passkeys';

export const passkeys: Record<keyof typeof idPasskeys, string> = {
    'passkeys.title': 'Passkeys',
    'passkeys.description': "Sign in without a password using your device's fingerprint, face, or PIN",
    'passkeys.empty_title': 'No passkeys yet',
    'passkeys.empty_description': 'Add a passkey to sign in without a password',
    'passkeys.add': 'Add passkey',
    'passkeys.name_label': 'Passkey name',
    'passkeys.name_placeholder': 'e.g. Work laptop, iPhone',
    'passkeys.name_hint': 'A name helps you recognize this passkey later.',
    'passkeys.register': 'Register passkey',
    'passkeys.registering': 'Registering...',
    'passkeys.cancel': 'Cancel',
    'passkeys.unsupported': 'This browser does not support passkeys.',
    'passkeys.added': 'Added',
    'passkeys.last_used': 'Last used',
    'passkeys.remove': 'Remove passkey',
    'passkeys.remove_title': 'Remove passkey?',
    'passkeys.remove_description': 'Once removed, this passkey can no longer be used to sign in.',
    'passkeys.remove_failed': 'The passkey could not be removed. Please try again.',
    'passkeys.removing': 'Removing...',
    'passkeys.code_hint':
        'Two-factor authentication is on. Enter the 6-digit code from your authenticator app to add a passkey.',
};
