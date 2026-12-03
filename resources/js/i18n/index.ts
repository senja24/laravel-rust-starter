import { usePage } from '@inertiajs/react';
import { useCallback, useEffect } from 'react';

import type { Locale } from '@/types';

import { admin as enAdmin } from './en/admin';
import { auth as enAuth } from './en/auth';
import { blog as enBlog } from './en/blog';
import { common as enCommon } from './en/common';
import { landing as enLanding } from './en/landing';
import { passkeys as enPasskeys } from './en/passkeys';
import { settings as enSettings } from './en/settings';
import { admin as idAdmin } from './id/admin';
import { auth as idAuth } from './id/auth';
import { blog as idBlog } from './id/blog';
import { common as idCommon } from './id/common';
import { landing as idLanding } from './id/landing';
import { passkeys as idPasskeys } from './id/passkeys';
import { settings as idSettings } from './id/settings';

const id = { ...idCommon, ...idLanding, ...idAuth, ...idAdmin, ...idBlog, ...idSettings, ...idPasskeys };

export type TKey = keyof typeof id;

const en: Record<TKey, string> = {
    ...enCommon,
    ...enLanding,
    ...enAuth,
    ...enAdmin,
    ...enBlog,
    ...enSettings,
    ...enPasskeys,
};

const dictionaries: Record<Locale, Record<TKey, string>> = { id, en };

function isKey(message: string): message is TKey {
    return Object.hasOwn(id, message);
}

/** Translates `message` when it is a known key (server error or flash keys); otherwise returns it unchanged. */
export function tr(message: string, locale: Locale = 'id'): string {
    return isKey(message) ? (dictionaries[locale] ?? dictionaries.id)[message] : message;
}

/** Returns `t(key)` bound to the shared `locale` prop, defaulting to Indonesian. */
export function useT(): (key: TKey) => string {
    const locale: Locale = usePage().props.locale === 'en' ? 'en' : 'id';

    return useCallback((key: TKey) => dictionaries[locale][key], [locale]);
}

/** Keeps `<html lang>` in sync with the shared `locale` prop. */
export function useDocumentLang(): void {
    const locale = usePage().props.locale;

    // Locale switches are Inertia visits, so the server-rendered <html lang> is not refreshed.
    useEffect(() => {
        document.documentElement.lang = locale === 'en' ? 'en' : 'id';
    }, [locale]);
}
