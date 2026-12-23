import ThemeSwitch from '../../components/ThemeSwitch';
import { useTranslation } from '../../lang';
import SettingsLayout from '../../layouts/SettingsLayout';

export default function Appearance() {
    const { t } = useTranslation();

    return (
        <SettingsLayout title={t('Appearance')} description={t('Choose the theme for this browser.')}>
            <ThemeSwitch />
        </SettingsLayout>
    );
}
