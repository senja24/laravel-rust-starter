import type { Editor } from '@tiptap/react';
import {
    BoldIcon,
    CodeIcon,
    Heading2Icon,
    Heading3Icon,
    Heading4Icon,
    ItalicIcon,
    LinkIcon,
    ListIcon,
    ListOrderedIcon,
    MinusIcon,
    Redo2Icon,
    SquareCodeIcon,
    StrikethroughIcon,
    TextQuoteIcon,
    UnderlineIcon,
    Undo2Icon,
    UnlinkIcon,
    type LucideIcon,
} from 'lucide-react';
import { toast } from '@/lib/toast';

import type { TKey } from '@/i18n';

type Translate = (key: TKey) => string;

export const ALLOWED_LINK = /^(https?:\/\/|mailto:)/i;

export type ToolbarState = {
    bold: boolean;
    italic: boolean;
    underline: boolean;
    strike: boolean;
    h2: boolean;
    h3: boolean;
    h4: boolean;
    bulletList: boolean;
    orderedList: boolean;
    blockquote: boolean;
    code: boolean;
    codeBlock: boolean;
    link: boolean;
    canUndo: boolean;
    canRedo: boolean;
};

export type ToolbarItem = {
    label: TKey;
    icon: LucideIcon;
    run: (editor: Editor, t: Translate) => void;
    pressed?: keyof ToolbarState;
    enabled?: keyof ToolbarState;
};

// Toolbar buttons that share a number sit together; a divider is drawn where the number changes.
export const groupOf: Partial<Record<TKey, number>> = {
    'admin.editor.bold': 1,
    'admin.editor.italic': 1,
    'admin.editor.underline': 1,
    'admin.editor.strike': 1,
    'admin.editor.h2': 2,
    'admin.editor.h3': 2,
    'admin.editor.h4': 2,
    'admin.editor.bullet_list': 3,
    'admin.editor.ordered_list': 3,
    'admin.editor.blockquote': 3,
    'admin.editor.code': 4,
    'admin.editor.code_block': 4,
    'admin.editor.hr': 4,
    'admin.editor.link': 5,
    'admin.editor.unlink': 5,
    'admin.editor.undo': 6,
    'admin.editor.redo': 6,
};

function promptLink(current: Editor, t: Translate) {
    const previous = current.getAttributes('link').href as string | undefined;
    const input = window.prompt(t('admin.editor.link_prompt'), previous ?? 'https://');

    if (input === null) {
        return;
    }

    const url = input.trim();

    if (url === '') {
        current.chain().focus().extendMarkRange('link').unsetLink().run();
        return;
    }

    if (!ALLOWED_LINK.test(url)) {
        toast.error(t('admin.editor.link_invalid'));
        return;
    }

    current.chain().focus().extendMarkRange('link').setLink({ href: url }).run();
}

export const toolbarItems: ToolbarItem[] = [
    {
        label: 'admin.editor.bold',
        icon: BoldIcon,
        pressed: 'bold',
        run: (e) => e.chain().focus().toggleBold().run(),
    },
    {
        label: 'admin.editor.italic',
        icon: ItalicIcon,
        pressed: 'italic',
        run: (e) => e.chain().focus().toggleItalic().run(),
    },
    {
        label: 'admin.editor.underline',
        icon: UnderlineIcon,
        pressed: 'underline',
        run: (e) => e.chain().focus().toggleUnderline().run(),
    },
    {
        label: 'admin.editor.strike',
        icon: StrikethroughIcon,
        pressed: 'strike',
        run: (e) => e.chain().focus().toggleStrike().run(),
    },
    {
        label: 'admin.editor.h2',
        icon: Heading2Icon,
        pressed: 'h2',
        run: (e) => e.chain().focus().toggleHeading({ level: 2 }).run(),
    },
    {
        label: 'admin.editor.h3',
        icon: Heading3Icon,
        pressed: 'h3',
        run: (e) => e.chain().focus().toggleHeading({ level: 3 }).run(),
    },
    {
        label: 'admin.editor.h4',
        icon: Heading4Icon,
        pressed: 'h4',
        run: (e) => e.chain().focus().toggleHeading({ level: 4 }).run(),
    },
    {
        label: 'admin.editor.bullet_list',
        icon: ListIcon,
        pressed: 'bulletList',
        run: (e) => e.chain().focus().toggleBulletList().run(),
    },
    {
        label: 'admin.editor.ordered_list',
        icon: ListOrderedIcon,
        pressed: 'orderedList',
        run: (e) => e.chain().focus().toggleOrderedList().run(),
    },
    {
        label: 'admin.editor.blockquote',
        icon: TextQuoteIcon,
        pressed: 'blockquote',
        run: (e) => e.chain().focus().toggleBlockquote().run(),
    },
    {
        label: 'admin.editor.code',
        icon: CodeIcon,
        pressed: 'code',
        run: (e) => e.chain().focus().toggleCode().run(),
    },
    {
        label: 'admin.editor.code_block',
        icon: SquareCodeIcon,
        pressed: 'codeBlock',
        run: (e) => e.chain().focus().toggleCodeBlock().run(),
    },
    { label: 'admin.editor.hr', icon: MinusIcon, run: (e) => e.chain().focus().setHorizontalRule().run() },
    { label: 'admin.editor.link', icon: LinkIcon, pressed: 'link', run: promptLink },
    {
        label: 'admin.editor.unlink',
        icon: UnlinkIcon,
        enabled: 'link',
        run: (e) => e.chain().focus().extendMarkRange('link').unsetLink().run(),
    },
    { label: 'admin.editor.undo', icon: Undo2Icon, enabled: 'canUndo', run: (e) => e.chain().focus().undo().run() },
    { label: 'admin.editor.redo', icon: Redo2Icon, enabled: 'canRedo', run: (e) => e.chain().focus().redo().run() },
];
