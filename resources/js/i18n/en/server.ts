import type { server as idServer } from '../id/server';

export const server: Record<keyof typeof idServer, string> = {
    'toast.post_saved': 'Post saved.',
    'toast.post_deleted': 'Post deleted.',
    'toast.post_published': 'Post published.',
    'toast.post_unpublished': 'Post moved back to draft.',
    'toast.category_saved': 'Category saved.',
    'toast.category_deleted': 'Category deleted.',
    'toast.category_in_use': 'This category is still used by posts, so it cannot be deleted yet.',
    'toast.tag_saved': 'Tag saved.',
    'toast.tag_deleted': 'Tag deleted.',
    'toast.user_updated': 'User role saved.',
    'toast.user_deleted': 'User deleted.',
    'toast.user_has_posts': 'This user still has posts, so they cannot be deleted yet.',
    'toast.last_admin': 'There must be at least one admin.',
    'error.slug_taken': 'This slug is already taken. Try another one.',
    'error.last_admin': 'There must be at least one admin. The last admin role cannot be changed.',
    'error.credentials': 'The email or password is incorrect.',
    'error.throttled': 'Too many login attempts. Please try again in a minute.',
    'toast.registered': 'Registration successful. Welcome!',
    'error.passkey_failed': 'The passkey could not be verified. Please try again.',
    'error.passkey_exists': 'This passkey is already registered.',
    'error.passkey_limit': 'You already have 10 passkeys. Remove one to add another.',
    'error.passkey_name': 'Enter a passkey name of at most 100 characters.',
    'error.passkey_two_factor': 'Enter your authentication code or a recovery code to add a passkey.',
    'toast.passkey_added': 'Passkey added.',
    'toast.passkey_removed': 'Passkey removed.',
    'error.reset_token_invalid': 'The password reset link is invalid or has expired.',
    'error.password_incorrect': 'The password is incorrect.',
    'error.two_factor_invalid': 'The authentication code is invalid.',
    'error.recovery_code_invalid': 'The recovery code is invalid.',
    'error.email_restore_invalid':
        'This email restore link was already used, has expired, or can no longer be applied.',
    'error.two_factor_required': 'Enter your authentication code or a recovery code to continue.',
    'error.two_factor_expired': 'Your verification session expired. Please log in again.',
    'error.too_many_attempts': 'Too many attempts. Please try again later.',
    'error.two_factor_restore_pending':
        "This account's email address was changed recently, and that change can still be undone with the link sent to the previous address. Use that link, or wait until it expires (7 days), before changing two-factor settings.",
    'error.email_change_restore_pending':
        'Your last email change can still be undone with the link sent to your previous address. Use that link, or wait until it expires (7 days), before changing your email again.',
    'error.account_changed': 'Your account changed while this was being saved. Reload the page and try again.',
    'status.reset_link_sent': 'If that email is registered, a password reset link has been sent.',
    'status.password_reset': 'Your password has been reset. Please log in.',
    'status.email_restored':
        'Your email address was restored and every device was signed out. Choose a new password with "Forgot password" to sign in.',
    'toast.profile_updated': 'Profile saved.',
    'toast.password_updated': 'Password updated.',
    'toast.two_factor_enabled': 'Two-factor authentication enabled.',
    'toast.two_factor_disabled': 'Two-factor authentication disabled.',
    'toast.recovery_codes_regenerated': 'Recovery codes regenerated.',
    'toast.account_deleted': 'Your account has been deleted.',
    'toast.two_factor_reset': "The user's two-factor authentication and passkeys were reset.",
    'error.two_factor_reset_nothing': 'This user has no two-factor authentication or passkeys to reset.',
    'error.two_factor_reset_actor_needs_two_factor':
        "Turn on two-factor authentication with an authenticator app on your own account before resetting another user's.",
    'error.two_factor_reset_restore_pending':
        'This user can still undo their last email change. Ask them to use the email restore link first.',
    'error.two_factor_reset_cap': "You have reached today's limit for two-factor resets. Try again tomorrow.",
    'error.passkey_restore_pending':
        "This account's email address was changed recently, and that change can still be undone with the link sent to the previous address. Use that link, or wait until it expires (7 days), before adding a passkey.",
    'error.role_change_actor_needs_two_factor':
        'Turn on two-factor authentication with an authenticator app on your own account before making someone an admin or removing an admin.',
    'error.two_factor_reset_cap_unavailable':
        "The daily reset limit can't be checked right now, so the reset was refused. Try again shortly.",
};
