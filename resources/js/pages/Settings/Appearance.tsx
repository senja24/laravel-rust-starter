import AppearanceTabs from '@/components/appearance-tabs';
import Heading from '@/components/heading';
import { useT } from '@/i18n';
import { prepareSettingsLayout, settingsLayout } from '@/layouts/settings/settings-shell';

export default function SettingsAppearance() {
    const t = useT();

    return (
        <>
            <div className="space-y-6">
                <Heading
                    variant="small"
                    title={t('settings.appearance.title')}
                    description={t('settings.appearance.description')}
                />
                <AppearanceTabs />
            </div>
        </>
    );
}

SettingsAppearance.layout = settingsLayout('settings.appearance.title', '/settings/appearance');
SettingsAppearance.prepare = prepareSettingsLayout;
