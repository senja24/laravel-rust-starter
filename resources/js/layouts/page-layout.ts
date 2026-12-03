import type { ComponentType } from 'react';

import type { TKey } from '@/i18n';
import type { SharedProps } from '@/types';

/** A breadcrumb a page declares statically; the layout translates `title`, so a persistent layout never needs page-level hooks. */
export type LayoutBreadcrumb = { title: TKey; href: string };

export type LayoutEntry = ComponentType<never> | [ComponentType<never>, object];

/** Optional async step a page runs before it renders (`Page.prepare`), called from `resolve` in `app.tsx`. */
export type PagePreparation = (page: { props: unknown }) => Promise<void>;

/** What a page assigns to its `layout` property: Inertia keeps the same layout components mounted across visits. */
export type PageLayout = LayoutEntry | LayoutEntry[] | ((props: SharedProps) => LayoutEntry | LayoutEntry[]);
