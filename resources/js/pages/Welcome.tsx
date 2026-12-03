import { Head, usePage } from '@inertiajs/react';

import Faq from '@/components/landing/Faq';
import Hero from '@/components/landing/Hero';
import LatestPosts from '@/components/landing/LatestPosts';
import PublicLayout from '@/layouts/public-layout';
import type { WelcomeProps } from '@/types';

export default function Welcome({ latest_posts }: WelcomeProps) {
    const { name } = usePage().props;

    return (
        <PublicLayout>
            <Head title={name} />
            <Hero />
            <LatestPosts posts={latest_posts} />
            <Faq />
        </PublicLayout>
    );
}
