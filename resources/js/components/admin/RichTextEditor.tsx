import { EditorContent, useEditor } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import { useEffect, useRef } from 'react';

import EditorToolbar from '@/components/admin/EditorToolbar';
import { ALLOWED_LINK } from '@/components/admin/editor-toolbar-items';

type Props = { value: string; onChange: (html: string) => void; labelledBy?: string };

export default function RichTextEditor({ value, onChange, labelledBy }: Props) {
    const onChangeRef = useRef(onChange);

    useEffect(() => {
        onChangeRef.current = onChange;
    }, [onChange]);

    const editor = useEditor({
        extensions: [
            StarterKit.configure({
                heading: { levels: [2, 3, 4] },
                // Applies the same allowlist to pasted, autolinked and parsed links as to the link prompt.
                link: { openOnClick: false, isAllowedUri: (url) => ALLOWED_LINK.test(url) },
            }),
        ],
        // Seeded once; later prop changes are not pushed back in, so typing never resets the cursor.
        content: value,
        immediatelyRender: false,
        editorProps: {
            attributes: {
                class: 'rich-html min-h-64 px-3 py-2 outline-none',
                role: 'textbox',
                'aria-multiline': 'true',
                ...(labelledBy ? { 'aria-labelledby': labelledBy } : {}),
            },
        },
        onUpdate: ({ editor: current }) => {
            onChangeRef.current(current.isEmpty ? '' : current.getHTML());
        },
    });

    return (
        <div className="overflow-hidden rounded-lg border border-input transition-[color,box-shadow] focus-within:border-ring focus-within:ring-[3px] focus-within:ring-ring/50">
            <EditorToolbar editor={editor} />
            <EditorContent editor={editor} />
        </div>
    );
}
