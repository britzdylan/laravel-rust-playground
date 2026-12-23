import ThemeSwitch from '../../components/ThemeSwitch';
import { useTranslation } from '../../lang';
import SettingsLayout from '../../layouts/SettingsLayout';

export default function Appearance() {
    const { t } = useTranslation();

    return (
        <SettingsLayout title={t('settings.appearance.title')} description={t('settings.appearance.description')}>
            <ThemeSwitch />
        </SettingsLayout>
    );
}
