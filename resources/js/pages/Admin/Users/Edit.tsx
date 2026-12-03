import { Link, useForm, usePage } from '@inertiajs/react';
import { ArrowLeft, Save } from 'lucide-react';
import { Field } from '@/components/form-field';
import type { FormEvent } from 'react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Spinner } from '@/components/ui/spinner';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useT } from '@/i18n';
import PageHeader from '@/components/admin/PageHeader';
import { adminLayout } from '@/layouts/admin-layout';
import { roleLabels } from '@/lib/roles';
import type { AdminUsersEditProps, Role } from '@/types';

// Keyed by id so Inertia's page component reuse never carries form state from one user to the next.
export default function AdminUsersEdit(props: AdminUsersEditProps) {
    return <UserEdit key={props.user.id} {...props} />;
}

function UserEdit({ user, roles }: AdminUsersEditProps) {
    const t = useT();
    const { props } = usePage();
    const isSelf = props.auth.user?.id === user.id;
    const form = useForm({ role: user.role });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.put(`/admin/users/${user.id}`);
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
                        <div className="flex flex-wrap gap-2">
                            <Button type="submit" disabled={form.processing || isSelf}>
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
