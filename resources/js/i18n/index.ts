import { usePage } from '@inertiajs/react';
import { useCallback, useEffect } from 'react';

import type { Locale } from '@/types';

import { common as enCommon } from './en/common';
import { server as enServer } from './en/server';
import { validation as enValidation } from './en/validation';
import { common as idCommon } from './id/common';
import { server as idServer } from './id/server';
import { validation as idValidation } from './id/validation';
import type { admin as idAdmin } from './id/admin';
import type { auth as idAuth } from './id/auth';
import type { blog as idBlog } from './id/blog';
import type { landing as idLanding } from './id/landing';
import type { passkeys as idPasskeys } from './id/passkeys';
import type { settings as idSettings } from './id/settings';

/** Every key of every namespace, so `t()` stays fully typed even though only some namespaces are loaded per page. */
type Dictionary = typeof idCommon &
    typeof idServer &
    typeof idValidation &
    typeof idAdmin &
    typeof idAuth &
    typeof idBlog &
    typeof idLanding &
    typeof idPasskeys &
    typeof idSettings;

export type TKey = keyof Dictionary;

type Messages = Partial<Record<TKey, string>>;

/**
 * The core is always loaded: shared chrome, validation messages, and every key the server can send (`toast.*`,
 * `error.*`, `status.*`), because a redirect can land on any page. Other namespaces register themselves when a
 * page or layout imports their module from `./namespaces`, so a page only ships the strings it uses.
 */
const dictionaries: Record<Locale, Messages> = {
    id: { ...idCommon, ...idServer, ...idValidation },
    en: { ...enCommon, ...enServer, ...enValidation },
};

/** Adds a namespace's messages for both locales; called once, as a side effect of importing its module. */
export function registerNamespace(namespace: { id: Messages; en: Messages }): void {
    Object.assign(dictionaries.id, namespace.id);
    Object.assign(dictionaries.en, namespace.en);
}

function isKey(message: string, dictionary: Messages): message is TKey {
    return Object.hasOwn(dictionary, message);
}

/** Translates `message` when it is a known key (server error or flash keys); otherwise returns it unchanged. */
export function tr(message: string, locale: Locale = 'id'): string {
    const dictionary = dictionaries[locale] ?? dictionaries.id;
    if (isKey(message, dictionary)) {
        return dictionary[message] ?? message;
    }

    // Validation errors arrive as `key|name=value|...`; each value fills `:name`, and a value that is itself a key (an attribute name) is translated too.
    const [key = '', ...params] = message.split('|');
    if (params.length === 0 || !isKey(key, dictionary)) {
        return message;
    }

    return params.reduce((text, param) => {
        const separator = param.indexOf('=');
        if (separator < 0) {
            return text;
        }
        const value = param.slice(separator + 1);

        return text.replaceAll(
            `:${param.slice(0, separator)}`,
            isKey(value, dictionary) ? (dictionary[value] ?? value) : value,
        );
    }, dictionary[key] ?? key);
}

/** Returns `t(key)` bound to the shared `locale` prop, defaulting to Indonesian. */
export function useT(): (key: TKey) => string {
    const locale: Locale = usePage().props.locale === 'en' ? 'en' : 'id';

    return useCallback((key: TKey) => dictionaries[locale][key] ?? key, [locale]);
}

/** Keeps `<html lang>` in sync with the shared `locale` prop. */
export function useDocumentLang(): void {
    const locale = usePage().props.locale;

    // Locale switches are Inertia visits, so the server-rendered <html lang> is not refreshed.
    useEffect(() => {
        document.documentElement.lang = locale === 'en' ? 'en' : 'id';
    }, [locale]);
}
