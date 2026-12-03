import { Link, useForm, usePage } from '@inertiajs/react';
import { ArrowLeft, Save, ShieldOff } from 'lucide-react';
import { Field } from '@/components/form-field';
import { useRef, useState, type FormEvent } from 'react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Spinner } from '@/components/ui/spinner';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useT } from '@/i18n';
import PageHeader from '@/components/admin/PageHeader';
import ResetTwoFactorDialog, { type ResetTwoFactorTarget } from '@/components/admin/ResetTwoFactorDialog';
import TwoFactorBadges from '@/components/admin/TwoFactorBadges';
import InputError from '@/components/input-error';
import SecondFactorField from '@/components/second-factor-field';
import { useSecondFactor } from '@/hooks/use-second-factor';
import { adminLayout } from '@/layouts/admin-layout';
import { roleLabels } from '@/lib/roles';
import type { AdminUsersEditProps, Role } from '@/types';

// Keyed by id so Inertia's page component reuse never carries form state from one user to the next.
export default function AdminUsersEdit(props: AdminUsersEditProps) {
    return <UserEdit key={props.user.id} {...props} />;
}

function UserEdit({ user, roles, actor_two_factor: actorTwoFactor }: AdminUsersEditProps) {
    const t = useT();
    const { props } = usePage();
    const isSelf = props.auth.user?.id === user.id;
    const form = useForm({ role: user.role, code: '', recovery_code: '' });
    const roleErrors = form.errors as Partial<Record<'code' | 'recovery_code', string>>;
    const secondFactor = useSecondFactor();
    // Making or unmaking an admin also needs the acting admin's own authenticator code.
    const changesAdmin = form.data.role !== user.role && (user.role === 'admin' || form.data.role === 'admin');
    const hasSignInFactors = user.two_factor_enabled || user.passkeys_count > 0;
    const resetBlockedBy = !actorTwoFactor
        ? t('admin.users.reset_needs_own_two_factor')
        : user.email_restore_pending
          ? t('admin.users.reset_restore_pending')
          : null;
    const [resetting, setResetting] = useState<ResetTwoFactorTarget | null>(null);
    const resetButton = useRef<HTMLButtonElement>(null);

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        // A stale password confirmation redirects to the confirm-password page, which brings the admin back here.
        form.transform((data) => (changesAdmin ? { role: data.role, ...secondFactor.value } : { role: data.role }));
        form.put(`/admin/users/${user.id}`, {
            // The server uses a code up even when the request fails, so every attempt needs a fresh one.
            onFinish: () => secondFactor.clear(),
        });
    }

    return (
        <>
            <PageHeader
                title={t('admin.users.edit_title')}
                description={t('admin.users.edit_description')}
                back={{ href: '/admin/users', label: t('admin.users.back') }}
            />
            <Card>
                <CardHeader>
                    <CardTitle>
                        <h2>{user.name}</h2>
                    </CardTitle>
                    <CardDescription>{user.email}</CardDescription>
                </CardHeader>
                <CardContent>
                    <form onSubmit={submit} className="flex flex-col gap-4">
                        <Field id="role" label={t('admin.users.field.role')} error={form.errors.role}>
                            {(control) => (
                                <Select
                                    name="role"
                                    required
                                    disabled={isSelf}
                                    value={form.data.role}
                                    onValueChange={(value) => {
                                        const role = roles.find((candidate) => candidate === value);

                                        if (role) {
                                            form.setData('role', role satisfies Role);
                                        }
                                    }}
                                >
                                    <SelectTrigger className="w-full" {...control}>
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectGroup>
                                            {roles.map((role) => (
                                                <SelectItem key={role} value={role}>
                                                    {t(roleLabels[role])}
                                                </SelectItem>
                                            ))}
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>
                            )}
                        </Field>
                        {changesAdmin &&
                            (actorTwoFactor ? (
                                <SecondFactorField
                                    state={secondFactor}
                                    id="role-change"
                                    error={roleErrors.code ?? roleErrors.recovery_code}
                                    disabled={form.processing}
                                    codeHint={t('admin.users.role_change_code_hint')}
                                />
                            ) : (
                                <InputError message={t('admin.users.role_change_needs_own_two_factor')} />
                            ))}
                        <div className="flex flex-wrap gap-2">
                            <Button
                                type="submit"
                                disabled={
                                    form.processing ||
                                    isSelf ||
                                    (changesAdmin && (!actorTwoFactor || secondFactor.missing))
                                }
                            >
                                {form.processing ? <Spinner /> : <Save aria-hidden="true" />}
                                {t('admin.actions.save')}
                            </Button>
                            <Button variant="outline" asChild>
                                <Link href="/admin/users" prefetch>
                                    <ArrowLeft aria-hidden="true" />
                                    {t('admin.actions.back')}
                                </Link>
                            </Button>
                        </div>
                    </form>
                </CardContent>
            </Card>
            <Card>
                <CardHeader>
                    <CardTitle>
                        <h2>{t('admin.users.security_title')}</h2>
                    </CardTitle>
                </CardHeader>
                <CardContent className="flex flex-col items-start gap-4">
                    {hasSignInFactors ? (
                        <TwoFactorBadges user={user} />
                    ) : (
                        <p className="text-sm text-muted-foreground">{t('admin.users.no_two_factor')}</p>
                    )}
                    {!isSelf && hasSignInFactors && (
                        <>
                            {resetBlockedBy && (
                                <p id="reset-two-factor-blocked" className="text-sm text-muted-foreground">
                                    {resetBlockedBy}
                                </p>
                            )}
                            <Button
                                ref={resetButton}
                                type="button"
                                variant="destructive"
                                disabled={resetBlockedBy !== null}
                                aria-describedby={resetBlockedBy ? 'reset-two-factor-blocked' : undefined}
                                onClick={() => setResetting({ id: user.id, name: user.name, email: user.email })}
                            >
                                <ShieldOff aria-hidden="true" />
                                {t('admin.users.reset_two_factor')}
                            </Button>
                        </>
                    )}
                </CardContent>
            </Card>
            <ResetTwoFactorDialog target={resetting} restoreFocus={resetButton} onClose={() => setResetting(null)} />
        </>
    );
}

AdminUsersEdit.layout = adminLayout({
    title: 'admin.users.edit_title',
    breadcrumbs: [
        { title: 'admin.nav.users', href: '/admin/users' },
        { title: 'admin.users.edit_title', href: '#' },
    ],
    width: 'narrow',
});
