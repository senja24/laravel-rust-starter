export type PasskeyItem = { id: number; name: string; created_at: string; last_used_at: string | null };
export type SecurityProps = {
    two_factor: { enabled: boolean; setup_pending: boolean; recovery_codes_remaining: number };
    passkeys: PasskeyItem[];
};
export type TwoFactorSetup = { svg: string; secret_key: string };
export type RecoveryCodes = string[];
export type ResetPasswordProps = { token: string; email: string; expired: boolean };
/** Proof of the second factor, which the server asks for before sensitive actions when two-factor is on. */
export type SecondFactor = { code: string } | { recovery_code: string };
export type RestoreEmailProps = { valid: boolean };
export type ProfileProps = { two_factor_enabled: boolean };
