import { registerNamespace } from '@/i18n';

import { passkeys as en } from '../en/passkeys';
import { passkeys as id } from '../id/passkeys';

registerNamespace({ id, en });
