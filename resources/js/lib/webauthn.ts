import type { TKey } from '@/i18n';

/** The server sends the WebAuthn options wrapped the way webauthn-rs serializes them. */
export type CreationChallenge = { publicKey: PublicKeyCredentialCreationOptionsJSON };
export type RequestChallenge = { publicKey: PublicKeyCredentialRequestOptionsJSON };

export function isWebAuthnSupported(): boolean {
    return (
        typeof window !== 'undefined' &&
        typeof window.PublicKeyCredential === 'function' &&
        typeof navigator.credentials?.create === 'function' &&
        typeof navigator.credentials?.get === 'function'
    );
}

/**
 * Creates a passkey and returns it as JSON for the server. Prefers the browser's own JSON helpers
 * and falls back to manual base64url conversion where they are missing.
 */
export async function createPasskey(challenge: CreationChallenge, signal?: AbortSignal): Promise<unknown> {
    const credential = await navigator.credentials.create({
        publicKey: creationOptions(challenge.publicKey),
        ...(signal && { signal }),
    });

    if (!(credential instanceof PublicKeyCredential)) {
        throw new Error('No passkey was created.');
    }

    return hasToJson(credential) ? credential.toJSON() : registrationToJson(credential);
}

/** Asks for any passkey of this site (usernameless) and returns the signed assertion as JSON. */
export async function getPasskey(challenge: RequestChallenge, signal?: AbortSignal): Promise<unknown> {
    const credential = await navigator.credentials.get({
        publicKey: requestOptions(challenge.publicKey),
        ...(signal && { signal }),
    });

    if (!(credential instanceof PublicKeyCredential)) {
        throw new Error('No passkey was selected.');
    }

    return hasToJson(credential) ? credential.toJSON() : assertionToJson(credential);
}

/** True when the user dismissed the browser prompt or it timed out (or the ceremony was aborted). */
export function isCancellation(error: unknown): boolean {
    return error instanceof DOMException && (error.name === 'NotAllowedError' || error.name === 'AbortError');
}

/** First message of a 422 body, which the server sends as a dictionary key (render it with `tr`). */
export function firstErrorKey(errors: Record<string, string | string[]>): string {
    const first = Object.values(errors)[0];

    return (Array.isArray(first) ? first[0] : first) ?? 'error.passkey_failed';
}

/** Maps a browser-side failure to a dictionary key. */
export function webAuthnErrorKey(error: unknown): TKey {
    if (error instanceof DOMException) {
        // Raised when the authenticator already holds one of the excluded credentials.
        if (error.name === 'InvalidStateError') {
            return 'error.passkey_exists';
        }
    }

    return 'error.passkey_failed';
}

function creationOptions(json: PublicKeyCredentialCreationOptionsJSON): PublicKeyCredentialCreationOptions {
    if (typeof PublicKeyCredential.parseCreationOptionsFromJSON === 'function') {
        return PublicKeyCredential.parseCreationOptionsFromJSON(json);
    }

    return {
        ...json,
        challenge: fromBase64Url(json.challenge),
        user: { ...json.user, id: fromBase64Url(json.user.id) },
        excludeCredentials: json.excludeCredentials?.map(descriptor),
    } as PublicKeyCredentialCreationOptions;
}

function requestOptions(json: PublicKeyCredentialRequestOptionsJSON): PublicKeyCredentialRequestOptions {
    if (typeof PublicKeyCredential.parseRequestOptionsFromJSON === 'function') {
        return PublicKeyCredential.parseRequestOptionsFromJSON(json);
    }

    return {
        ...json,
        challenge: fromBase64Url(json.challenge),
        allowCredentials: json.allowCredentials?.map(descriptor),
    } as PublicKeyCredentialRequestOptions;
}

function descriptor(json: PublicKeyCredentialDescriptorJSON): PublicKeyCredentialDescriptor {
    return {
        type: 'public-key',
        id: fromBase64Url(json.id),
        transports: json.transports as AuthenticatorTransport[] | undefined,
    };
}

function hasToJson(credential: PublicKeyCredential): credential is PublicKeyCredential & { toJSON(): unknown } {
    return typeof credential.toJSON === 'function';
}

function registrationToJson(credential: PublicKeyCredential) {
    const response = credential.response as AuthenticatorAttestationResponse;

    return {
        id: credential.id,
        rawId: toBase64Url(credential.rawId),
        type: credential.type,
        response: {
            attestationObject: toBase64Url(response.attestationObject),
            clientDataJSON: toBase64Url(response.clientDataJSON),
            transports: typeof response.getTransports === 'function' ? response.getTransports() : [],
        },
        clientExtensionResults: credential.getClientExtensionResults(),
    };
}

function assertionToJson(credential: PublicKeyCredential) {
    const response = credential.response as AuthenticatorAssertionResponse;

    return {
        id: credential.id,
        rawId: toBase64Url(credential.rawId),
        type: credential.type,
        response: {
            authenticatorData: toBase64Url(response.authenticatorData),
            clientDataJSON: toBase64Url(response.clientDataJSON),
            signature: toBase64Url(response.signature),
            userHandle: response.userHandle ? toBase64Url(response.userHandle) : null,
        },
        clientExtensionResults: credential.getClientExtensionResults(),
    };
}

function toBase64Url(buffer: ArrayBuffer): string {
    let binary = '';

    for (const byte of new Uint8Array(buffer)) {
        binary += String.fromCharCode(byte);
    }

    return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function fromBase64Url(value: string): ArrayBuffer {
    const base64 = value
        .replace(/-/g, '+')
        .replace(/_/g, '/')
        .padEnd(Math.ceil(value.length / 4) * 4, '=');
    const binary = atob(base64);
    const bytes = new Uint8Array(binary.length);

    for (let i = 0; i < binary.length; i++) {
        bytes[i] = binary.charCodeAt(i);
    }

    return bytes.buffer;
}
